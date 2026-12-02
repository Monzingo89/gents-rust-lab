"""Installed local author trials with governed custody and frozen Rust acceptance.

Opt in explicitly; run under local_evaluate.run_check for owned process-group bounds.
No model download, retry, production qualification or source promotion.
"""

import argparse
import hashlib
import json
import time
import uuid
from pathlib import Path
from typing import Any

import local_sqlite as sqlite3
from experiment_loop import Controller
from local_trial import local_trial

ROOT = Path(__file__).resolve().parents[1]
MODELS = {
    "qwen3-4b": (
        "models/qwen3-4b-instruct/Qwen3-4B-Q4_K_M.gguf",
        "7485fe6f11af29433bc51cab58009521f205840f5b4ae3a32fa7f92e8534fdf5",
    ),
    "qwen3-8b": (
        "models/qwen3-8b/Qwen3-8B-Q4_K_M.gguf",
        "d98cdcbd03e17ce47681435b5150e34c1417f50b5c0019dd560e4882c5745785",
    ),
    "qwen3.8-27b": (
        "models/qwen3.8-27b-planner-judge/Qwen3.8-27B-UD-Q4_K_M.gguf",
        "322e194ff79741c7baa497c240f677f54b201b0efab44ca8e50f122b39123482",
    ),
}


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def save(path, value):
    path.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--model", choices=MODELS, required=True)
    parser.add_argument(
        "--prompt-profile",
        choices=("full", "focused"),
        default="full",
        help="Existing owner-frozen candidate context mode; default preserves the original example",
    )
    parser.add_argument(
        "--campaign",
        choices=("single", "repair"),
        default="single",
        help="Run one frozen trial or the existing bounded rejection-repair campaign",
    )
    args = parser.parse_args()
    model_relative, model_sha = MODELS[args.model]
    model_path = ROOT / model_relative
    if model_path.is_symlink() or digest(model_path) != model_sha:
        raise ValueError("Installed trial model pin mismatch; no download attempted")
    identifier = "rust-live-" + uuid.uuid4().hex[:20]
    output = ROOT / "data/local-evaluation" / identifier
    output.mkdir(parents=True, mode=0o700)
    inputs = ROOT / "data/experiment-inputs" / identifier
    inputs.mkdir(parents=True, mode=0o700)
    tests = ROOT / "scripts/fixtures/chunk-boundary-acceptance.rs"
    # Existing native adapter owns the candidate module; remove only the
    # standalone fixture's include, exactly as docs/145 specifies.
    wrapper = 'mod candidate {include!(env!("GENTS_CANDIDATE_SOURCE"));}\n'
    assert tests.read_text().count(wrapper) == 1
    suite = tests.read_text().replace(wrapper, "")
    (inputs / "acceptance.rs").write_text(suite)
    signal = inputs / "evidence.json"
    save(signal, {"owner_evaluation": "frozen; not yet dispatched"})
    plan_name = (
        "config/experiment-loop.focused-example.json"
        if args.campaign == "repair"
        else "config/experiment-loop.rust-example.json"
    )
    plan_path = ROOT / plan_name
    plan = json.loads(plan_path.read_bytes())
    plan["company"] = identifier
    plan["evidence_paths"] = [str(signal.relative_to(ROOT))]
    for experiment in plan["experiments"]:
        workflow = experiment["candidate_workflow"]
        if args.prompt_profile == "focused":
            workflow["prompt_profile"] = "focused"
        else:
            workflow.pop("prompt_profile", None)
    spec = plan["experiments"][0]["evaluation"]
    assert digest(inputs / "acceptance.rs") == spec["tests_sha256"], (
        "Original acceptance changed"
    )
    for experiment in plan["experiments"]:
        experiment["evaluation"]["tests_path"] = str(
            (inputs / "acceptance.rs").relative_to(ROOT)
        )
    model = {
        "provider": "local",
        "model": args.model + " bounded Rust candidate trial",
        "path": model_relative,
        "context_tokens": 8192,
        "local_reasoning_tokens": 512,
        "local_final_tokens": 2048,
    }
    config = {
        "company_mode": True,
        "company_tools": True,
        "admin_judge": model,
        "agents": [
            {
                "id": "Engineer Gent",
                "assignment": "frozen quarantined author",
                "planner": model,
                "worker": model,
            }
        ],
        "max_steps": 1,
        "max_tokens": 2048,
        "max_run_seconds": 180,
    }
    save(output / "config.json", config)
    criteria = {
        "plan": plan,
        "config": config,
        "model_sha256": model_sha,
        "harness_sha256": digest(ROOT / "target/debug/gents-harness"),
        "probe_sha256": digest(Path(__file__)),
        "acceptance_fixture_sha256": digest(tests),
        "example_plan_sha256": digest(plan_path),
        "plan_path": plan_name,
        "campaign": args.campaign,
        "deadline_seconds": 210,
        "production_profile_admission": False,
    }
    (output / "probe-source.py").write_bytes(Path(__file__).read_bytes())
    save(output / "criteria.json", criteria)
    criteria_sha = digest(output / "criteria.json")
    report = {
        "schema_version": 1,
        "criteria_sha256": criteria_sha,
        "model_sha256": model_sha,
        "model_path": model_relative,
        "prompt_profile": args.prompt_profile,
        "campaign": args.campaign,
        "verified_task_completion": False,
        "generative_model_calls": None,
        "paid_calls": None,
        "actual_provider_cost_usd": None,
        "estimated_total_cost_usd": None,
        "cache_hit_ratio": None,
        "promotion_authorized": False,
        "production_profile_admission": False,
        "scope": "One pure Rust task against the unchanged frozen owner suite",
    }
    began = time.monotonic()
    trial = None
    try:
        with local_trial(ROOT, output / "config.json", output) as trial:
            api = trial.api
            controller = Controller(ROOT, identifier, api)
            api(
                "/api/companies/" + identifier,
                {"op": "register", "name": "Isolated native Rust trial"},
            )
            report["freeze"] = controller.freeze(plan)
            # Explicit host signal after freezing, not model-selected scheduling.
            save(
                signal,
                {
                    "owner_evaluation": (
                        "dispatch the frozen local Rust repair campaign"
                        if args.campaign == "repair"
                        else "dispatch the frozen one-call trial"
                    )
                },
            )
            dispatched = controller.poll()
            report["dispatch"] = dispatched
            assert dispatched["status"] == "dispatched", dispatched
            started = time.monotonic()
            deadline = started + 210
            last_result = None
            while True:
                observed = controller.poll()
                if observed["status"] == "result":
                    last_result = observed
                    if args.campaign == "single":
                        break
                    time.sleep(0.2)
                    continue
                if observed["status"] == "exhausted":
                    break
                if observed["status"] in {"observing", "dispatched", "skipped"}:
                    if time.monotonic() > deadline:
                        raise AssertionError(
                            "Frozen trial did not reach a confirmed result; no replay"
                        )
                    time.sleep(0.2)
                    continue
                if time.monotonic() > deadline:
                    if observed.get("run_id"):
                        api(f"/api/runs/{observed['run_id']}/cancel", {})
                    raise AssertionError(
                        "Frozen trial did not reach a confirmed result; no replay"
                    )
                time.sleep(0.2)
            report["task_elapsed_seconds"] = time.monotonic() - started
            report["controller"] = controller.status()
            calls: list[dict[str, Any]] = []
            trial_results: list[dict[str, Any]] = []
            for trial_record in report["controller"]["trials"]:
                trial_run = trial_record["run_id"]
                snapshot = json.loads(
                    (controller.folder / trial_run / "observed-run.json").read_bytes()
                )
                calls.extend(
                    event
                    for event in snapshot["events"]
                    if event.get("reply") is not None
                )
                if isinstance(trial_record.get("result"), dict):
                    trial_results.append(trial_record["result"])
            report["call_receipts"] = calls
            with sqlite3.connect(
                ROOT / "data/companies" / identifier / "brain.sqlite3"
            ) as db:
                reservations = db.execute(
                    "SELECT COUNT(*) FROM inference_attempt_reservations"
                ).fetchone_required()[0]
            report["inference_attempt_reservations"] = reservations
            native = bool(calls) and all(
                isinstance(event["reply"].get("local_execution"), dict)
                for event in calls
            )
            if native:
                usages = [event["reply"]["usage"] for event in calls]
                locals_ = [event["reply"]["local_execution"] for event in calls]
                context_tokens = sorted(
                    {
                        local.get("observed_context_tokens")
                        for local in locals_
                        if local.get("observed_context_tokens") is not None
                    }
                )
                resident_bytes = [
                    None
                    if local.get("resident_kib") is None
                    else local["resident_kib"] * 1024
                    for local in locals_
                ]
                report.update(
                    generative_model_calls=len(calls),
                    paid_calls=0,
                    actual_provider_cost_usd=sum(
                        usage.get("cost_usd", 0) for usage in usages
                    ),
                    input_tokens=sum(usage.get("input", 0) for usage in usages),
                    output_tokens=sum(usage.get("output", 0) for usage in usages),
                    observed_context_tokens=(
                        (context_tokens[0] if context_tokens else None)
                        if len(calls) == 1
                        else context_tokens
                    ),
                    resident_memory_bytes=(
                        resident_bytes[0]
                        if len(resident_bytes) == 1 and len(calls) == 1
                        else resident_bytes
                    ),
                    memory_scope="Backend RSS at reply, not peak or GPU allocation",
                )
            final_result = trial_results[-1] if trial_results else None
            report["observed"] = (
                last_result
                if last_result is not None
                else {"status": "exhausted", "result": final_result}
            )
            assert (
                digest(output / "criteria.json") == criteria_sha
                and digest(model_path) == model_sha
            )
            report["verified_task_completion"] = (
                native
                and reservations == len(calls)
                and final_result is not None
                and final_result["independently_accepted"] is True
                and report["actual_provider_cost_usd"] == 0
            )
    except Exception as error:
        report["error_type"] = type(error).__name__
        raise
    finally:
        report["harness_exit_code"] = None if trial is None else trial.child.returncode
        report["shutdown_forced"] = None if trial is None else trial.shutdown_forced
        report["startup_id"] = None if trial is None else trial.startup_id
        report["elapsed_seconds"] = time.monotonic() - began
        report["experiment_ledger"] = "data/experiment-loops/" + identifier
        save(output / "report.json", report)
        print(
            json.dumps(
                {
                    "report": str(output / "report.json"),
                    "verified_task_completion": report["verified_task_completion"],
                }
            ),
            flush=True,
        )
    return 0 if report["verified_task_completion"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
