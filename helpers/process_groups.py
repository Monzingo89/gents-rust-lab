"""Bounded cleanup of a caller-owned POSIX process group.

Permission errors require independent liveness evidence. This helper creates no
process or authority; callers retain ownership of their child and cleanup result.
"""

import os
import signal
import subprocess
import time


def active_group(pid: int) -> bool:
    """Independent liveness observation; permission failure is not absence."""
    result = subprocess.run(
        ["/bin/ps", "-axo", "pgid=,stat="],
        capture_output=True,
        text=True,
        timeout=1,
        env={"PATH": "/usr/bin:/bin", "LC_ALL": "C"},
        check=False,
    )
    if result.returncode != 0:
        raise RuntimeError("Could not reconcile owned process-group liveness")
    for line in result.stdout.splitlines():
        fields = line.split()
        if len(fields) != 2 or not fields[0].isdigit():
            raise RuntimeError("Malformed process-group observation")
        if int(fields[0]) == pid and not fields[1].startswith("Z"):
            return True
    return False


def stop_group(
    child: subprocess.Popen[bytes] | subprocess.Popen[str],
    *,
    grace_seconds: float = 2.0,
) -> bool:
    def send(sig: int) -> bool:
        try:
            os.killpg(child.pid, sig)
            return True
        except ProcessLookupError:
            return False
        except PermissionError:
            alive = active_group(child.pid)
            if sig == 0 or not alive:
                return alive
            raise  # An active group that cannot be signalled is not cleaned up.

    send(signal.SIGTERM)
    deadline = time.monotonic() + grace_seconds
    while True:
        child.poll()  # Reap the leader even when descendants still hold the group.
        if not send(0):
            child.wait(timeout=1)
            return False
        if time.monotonic() >= deadline:
            send(signal.SIGKILL)
            child.wait(timeout=1)
            return True
        time.sleep(0.025)
