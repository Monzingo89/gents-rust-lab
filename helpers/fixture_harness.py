"""Equivalent legacy fixture startup and polling; authority stays with fixtures."""

import shutil
import subprocess
import time


def wait_for(action, predicate):
    deadline = time.monotonic() + 30
    while time.monotonic() < deadline:
        try:
            value = action()
            if predicate(value):
                return value
        except OSError:
            pass
        time.sleep(0.1)
    raise AssertionError("QA recovery fixture timed out")


def start_harness(repo, root, env, request, wait_for):
    child = subprocess.Popen(
        [str(repo / "target/debug/gents-harness")],
        cwd=root,
        env=env,
        stdout=subprocess.DEVNULL,
    )
    try:
        wait_for(lambda: request("/api/config"), bool)
        return child
    except Exception:
        child.terminate()
        child.wait(timeout=15)
        raise


def stage_company_broker(repo, root):
    """Copy explicit current broker inputs into a disposable fixture root."""
    sources = (
        "scripts/company_tools.py",
        "scripts/_bootstrap.py",
        "config/public-network-policy.json",
        "helpers/__init__.py",
        "helpers/integrity.py",
        "helpers/public_research.py",
        "repository/__init__.py",
        "repository/model_inventory.py",
        "repository/local_sqlite.py",
        "service/__init__.py",
        "service/company_tools.py",
        "service/public_network.py",
        "service/company_client.py",
        "service/company_schedule.py",
        "extensions/__init__.py",
        "extensions/vision_tools.py",
        "extensions/document_renderer.py",
        "extensions/pdf_tools.py",
        "extensions/role_training.py",
        "extensions/weight_training_profiles.py",
        "extensions/weight_prompt_formats.py",
        "extensions/weight_task_evaluation.py",
    )
    for source in sources:
        target = root / source
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(repo / source, target)


def stop_harness(process):
    if process is None:
        return
    process.terminate()
    assert process.wait(timeout=15) == 0


def wait_foreground(request, expected):
    deadline = time.monotonic() + 5
    while True:
        value = request("/api/office/activity")["foreground"]["async_task_jobs"]
        if value == expected:
            return
        assert time.monotonic() < deadline, (value, expected)
        time.sleep(0.01)
