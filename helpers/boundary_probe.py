"""Original bounded subprocess protocol for native sandbox boundary checks."""

import os
import signal
import subprocess


def bounded(command, **kwargs):
    process = subprocess.Popen(
        command,
        start_new_session=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        **kwargs,
    )
    try:
        stdout, stderr = process.communicate(timeout=20)
    except subprocess.TimeoutExpired:
        os.killpg(process.pid, signal.SIGKILL)
        process.communicate()
        raise RuntimeError("finite boundary probe deadline exceeded") from None
    finally:
        try:
            os.killpg(process.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
    if process.returncode:
        raise RuntimeError(
            f"boundary probe exit {process.returncode}; stdout={stdout[:2000]!r}; stderr={stderr[:1000]!r}"
        )
    if not isinstance(stdout, bytes):
        raise TypeError("Boundary probe requires binary subprocess output")
    return stdout
