"""Run first-party Python unit tests in the environments that support them."""

from __future__ import annotations

import os
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MEDIA_TESTS = {path.name for path in (ROOT / "scripts").glob("test_audio_*.py")}
DOCUMENT_TESTS = {"test_item_documents.py"}


def python_for(environment: str) -> Path:
    executable = ROOT / environment / "bin" / "python"
    if not executable.is_file():
        raise SystemExit(
            f"Missing {executable}; install the pinned environment from config/*-requirements.txt"
        )
    return executable


def run(python: Path, arguments: list[str]) -> int:
    environment = os.environ.copy()
    paths = [str(ROOT), str(ROOT / "scripts"), str(ROOT / "mcp")]
    if environment.get("PYTHONPATH"):
        paths.append(environment["PYTHONPATH"])
    environment["PYTHONPATH"] = os.pathsep.join(paths)
    return subprocess.run(
        [str(python), "-m", "unittest", *arguments],
        cwd=ROOT,
        env=environment,
        check=False,
    ).returncode


def main() -> int:
    test_files = sorted((ROOT / "scripts").glob("test_*.py"))
    general = [
        path.stem
        for path in test_files
        if path.name not in MEDIA_TESTS | DOCUMENT_TESTS
    ]
    commands = (
        (
            ".venv",
            [*general],
        ),
        (".venv-media", ["discover", "-s", "scripts", "-p", "test_audio_*.py"]),
        (
            ".venv-inference",
            ["discover", "-s", "scripts", "-p", "test_item_documents.py"],
        ),
    )
    for environment, arguments in commands:
        print(f"[{environment}]", flush=True)
        if run(python_for(environment), arguments):
            return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
