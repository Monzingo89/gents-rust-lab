#!/usr/bin/env python3
"""One frozen local decomposition diagnostic; no production model qualification."""

import argparse
import json
import sqlite3
import time
import uuid
from pathlib import Path
from typing import Any

from _bootstrap import ROOT

from extensions.native_trial_models import MODELS
from helpers.integrity import file_sha256 as file_sha
from service.local_trial import local_trial


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--model", choices=tuple(MODELS), default="qwen3-4b")
    args = parser.parse_args()
    relative, expected = MODELS[args.model]
    weights = ROOT / relative
    if not weights.is_file() or weights.is_symlink() or file_sha(weights) != expected:
        raise RuntimeError(
            "Installed pinned local model unavailable; no download attempted"
        )
    output = ROOT / "data/task-graph-live" / str(uuid.uuid4())
    output.mkdir(parents=True, mode=0o700)
    company = "graph-live-" + output.name[:8]
    model = {
        "provider": "local",
        "model": "Existing bounded graph diagnostic",
        "path": relative,
        "context_tokens": 8192,
        "local_reasoning_tokens": 256,
        "local_final_tokens": 768,
    }
    config: dict[str, Any] = {
        "company_mode": True,
        "company_tools": True,
        "admin_judge": model,
        "agents": [
            {
                "id": "Diagnostic",
                "assignment": "read-only diagnostic",
                "planner": model,
                "worker": model,
            }
        ],
        "max_steps": 1,
        "max_tokens": 1536,
        "max_run_seconds": 180,
        "task_workflows": {
            "models": {
                "trial": {
                    "model": model,
                    "sha256": expected,
                    "memory_estimate": {
                        "weights_bytes": weights.stat().st_size,
                        "adapters_bytes": 0,
                        "kv_bytes": 512 * 1024**2,
                        "context_bytes": 32 * 1024**2,
                        "runtime_bytes": 1024**3,
                        "headroom_bytes": 2 * 1024**3,
                        "provenance": "Existing conservative isolated trial estimate; RSS reported separately",
                    },
                    "evaluated_profiles": ["intake", "general"],
                    "evaluation_reference": "This isolated diagnostic is not production profile admission",
                }
            },
            "default_model": "trial",
            "max_calls": 6,
            "total_generation_tokens": 8192,
            "per_call_tokens": 1024,
            "deadline_seconds": 120,
            "max_retries": 0,
            "max_pending_jobs": 1,
            "concurrency": 1,
            "resident_budget_bytes": (6 if args.model == "qwen3-4b" else 9) * 1024**3,
            "allow_parametric_answers": True,
            "adaptive": {
                "intake": {"model": "trial", "tokens": 1536, "max_repairs": 0},
                "max_replans": 0,
                "rules": [],
            },
        },
    }
    configpath = output / "config.json"
    configpath.write_text(json.dumps(config, indent=2) + "\n")
    task = {
        "original_ask": "As a task-graph diagnostic, independently check each supplied label has two words. Compare both independent checks in a third work packet, then integrate them. Do not add a manager or repeat the final integration. Return only both original labels separated by ' | ', retaining their supplied order.",
        "supplied_context": {
            "first_label": "Blue Cedar",
            "second_label": "Amber Finch",
        },
        "constraints": [
            "Local inference only; no tools, files, external research or paid services"
        ],
        "output": {"format": "text", "language": "en"},
    }
    criteria = {
        "input": task,
        "answer": "Blue Cedar | Amber Finch",
        "template": "decompose/v1",
        "work_packets": 3,
        "independent_roots": 2,
        "max_calls": 6,
        "max_tokens": 8192,
        "max_retries": 0,
        "max_replans": 0,
        "deadline_seconds": 120,
        "model_sha256": expected,
        "model_key": args.model,
        "harness_sha256": file_sha(ROOT / "target/debug/gents-harness"),
        "probe_sha256": file_sha(Path(__file__)),
        "config_sha256": file_sha(configpath),
        "scope": "Explicit topology diagnostic with model-proposed work packets; not arbitrary CEO strategy or task qualification",
    }
    frozen = (json.dumps(criteria, sort_keys=True, indent=2) + "\n").encode()
    (output / "criteria.json").write_bytes(frozen)
    (output / "probe-source.py").write_bytes(Path(__file__).read_bytes())
    began = time.monotonic()
    try:
        with local_trial(ROOT, configpath, output) as trial:
            api = trial.api
            api(
                "/api/companies/" + company,
                {"op": "register", "name": "Isolated local task graph diagnostic"},
            )
            route = "/api/companies/" + company + "/tasks"
            started = api(route, {"op": "execute_workflow", "input": task})
            task_id = started["request"]["task_id"]
            deadline = time.monotonic() + 145
            while True:
                result = api(route, {"op": "status", "task_id": task_id})
                if result["status"] != "running":
                    break
                if time.monotonic() >= deadline:
                    api(route, {"op": "cancel_task", "task_id": task_id})
                    raise RuntimeError("Original bounded graph diagnostic deadline")
                time.sleep(0.2)
            plan = result.get("plan") or {}
            nodes = plan.get("nodes") or []
            with sqlite3.connect(
                ROOT / "data/companies" / company / "brain.sqlite3"
            ) as db:
                receipts = [
                    {"kind": kind, "body": json.loads(body)}
                    for kind, body in db.execute(
                        "SELECT kind,body FROM audit WHERE kind IN ('task_model_dispatch','task_model_return') ORDER BY seq"
                    )
                ]
                frames = [
                    json.loads(row[0])
                    for row in db.execute(
                        "SELECT body FROM task_workflow_checkpoints_v1"
                    )
                ]
            returned = [r["body"] for r in receipts if r["kind"] == "task_model_return"]
            normalized_input = {
                "deliverable": "",
                "proposed_acceptance": [],
                "temporal_scope": "",
                "intent": "answer",
                "extraction": None,
                **task,
            }
            checks = {
                "generated": result["status"] == "generated",
                "literal_answer": (result.get("answer") or "").strip()
                == criteria["answer"],
                "declarative_graph": plan.get("template") == criteria["template"],
                "work_packets": len(nodes) == criteria["work_packets"] + 1,
                "independent_roots": sum(not node["dependencies"] for node in nodes)
                == 2,
                "node_objectives": bool(nodes)
                and all(node.get("objective") for node in nodes[:-1]),
                "requested_dependencies": len(nodes) == 4
                and not nodes[0]["dependencies"]
                and not nodes[1]["dependencies"]
                and set(nodes[2]["dependencies"]) == {nodes[0]["id"], nodes[1]["id"]}
                and nodes[3]["id"] == "final"
                and nodes[3]["dependencies"] == [nodes[2]["id"]],
                "current_checkpoint": len(frames) == 1
                and frames[0]["request"]["input"] == normalized_input,
                "native_returns": bool(returned)
                and all(
                    r["native_dispatch_receipt"] and not r["fixture"] for r in returned
                ),
                "budget": len(returned) <= criteria["max_calls"],
                "unverified_runtime_label": result["verification_state"]
                == "generation_only_unverified",
                "criteria_unchanged": (output / "criteria.json").read_bytes() == frozen,
            }
            report = {
                "scope": criteria["scope"],
                "passed": all(checks.values()),
                "checks": checks,
                "criteria_sha256": file_sha(output / "criteria.json"),
                "result": result,
                "call_receipts": receipts,
                "checkpoint_consumption": [f["consumption"] for f in frames],
                "native_return_count": len(returned),
                "paid_calls": 0,
                "reported_provider_fee_usd": 0
                if returned and all(r["provider_cost_usd"] == 0 for r in returned)
                else None,
                "total_operating_and_development_cost_usd": None,
                "elapsed_seconds": time.monotonic() - began,
            }
            (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")
            print(
                json.dumps(
                    {
                        "report": str(output / "report.json"),
                        "passed": report["passed"],
                        "checks": checks,
                    }
                ),
                flush=True,
            )
            if not report["passed"]:
                raise RuntimeError(
                    "Frozen graph diagnostic failed; retained outputs remain unverified"
                )
    finally:
        store = ROOT / "data/companies" / company
        if store.is_dir() and not store.is_symlink():
            store.rename(output / "company-checkpoint")


if __name__ == "__main__":
    main()
