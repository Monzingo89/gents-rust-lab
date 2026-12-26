"""Run explicit audio probes inside their caller-selected, unchanged sandbox."""

import subprocess
from pathlib import Path

from helpers.python_sources import stage_sources


def environment(work: Path, *, cache_home: bool = True) -> dict[str, str]:
    value = {
        "HOME": str(work),
        "TMPDIR": str(work),
        "HF_HUB_OFFLINE": "1",
        "TRANSFORMERS_OFFLINE": "1",
        "OMP_NUM_THREADS": "2",
        "LC_ALL": "C",
    }
    if cache_home:
        value["HF_HOME"] = str(work)
    return value


def run_program(
    root: Path,
    work: Path,
    *,
    modules: list[str],
    code: str,
    program_name: str,
    log_name: str,
    profile: str,
    cpu_seconds: int,
    timeout: int,
    environment: dict[str, str],
    imports: str = "",
) -> int:
    folder = stage_sources(root, work, modules)
    program = (
        "import sys, json, resource\nfrom pathlib import Path\n"
        f"sys.path.insert(0, {str(folder)!r})\n"
        + imports
        + f"resource.setrlimit(resource.RLIMIT_CPU, ({cpu_seconds}, {cpu_seconds}))\n"
        + code
    )
    (work / program_name).write_text(program)
    with (work / log_name).open("xb") as log:
        return subprocess.run(
            [
                "/usr/bin/sandbox-exec",
                "-p",
                profile,
                str(root / ".venv-media/bin/python"),
                "-I",
                "-u",
                "-c",
                program,
            ],
            cwd=work,
            env=environment,
            stdin=subprocess.DEVNULL,
            stdout=log,
            stderr=log,
            timeout=timeout,
            check=False,
        ).returncode
