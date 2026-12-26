"""Bounded owner-side checks; success requires verified process-group cleanup."""

import hashlib
import json
import subprocess
import time

from helpers import ROOT, process_groups


def run_check(name, command, timeout, folder, env):
    started = time.perf_counter()
    timed_out = False
    cleanup_failure = None
    log_path = folder / f"{name}.log"
    with log_path.open("wb") as log:
        try:
            child = subprocess.Popen(
                command,
                cwd=ROOT,
                env=env,
                stdout=log,
                stderr=subprocess.STDOUT,
                start_new_session=True,
            )
        except OSError as error:
            log.write(f"Could not start {command[0]}: {error}\n".encode())
            return {
                "name": name,
                "command": command,
                "passed": False,
                "exit_code": None,
                "timed_out": False,
                "log": log_path.name,
            }
        try:
            code = child.wait(timeout=timeout)
        except subprocess.TimeoutExpired:
            timed_out = True
            code = None
        finally:
            # Reap the owned group even after its leader exits. A signal error
            # is not absence; shared cleanup independently checks liveness.
            try:
                process_groups.stop_group(child, grace_seconds=5)
                if process_groups.active_group(child.pid):
                    raise RuntimeError(
                        "Owned process group is still active after cleanup"
                    )
            except (OSError, RuntimeError, subprocess.SubprocessError) as error:
                cleanup_failure = {
                    "type": type(error).__name__,
                    "process_group": child.pid,
                    "verified": False,
                }
                log.write(
                    f"Supervisor cleanup not verified ({type(error).__name__}); owned process group {child.pid}.\n".encode()
                )
    raw = log_path.read_bytes()
    observations = []
    for line in raw.decode(errors="replace").splitlines():
        try:
            value = json.loads(line)
            if isinstance(value, dict):
                observations.append(value)
        except ValueError:
            pass
    result = {
        "name": name,
        "command": command,
        "passed": code == 0 and not timed_out and cleanup_failure is None,
        "exit_code": code,
        "timed_out": timed_out,
        "elapsed_ms": round((time.perf_counter() - started) * 1000, 3),
        "log": log_path.name,
        "log_sha256": hashlib.sha256(raw).hexdigest(),
        "observations": observations,
    }
    if cleanup_failure is not None:
        result["cleanup_failure"] = cleanup_failure
    return result
