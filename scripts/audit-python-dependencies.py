#!/usr/bin/env python3
"""Audit every tracked Python environment, including resolved dev dependencies."""

import json
import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def main():
    paths = (
        subprocess.check_output(["git", "ls-files", "-z"], cwd=ROOT)
        .decode()
        .split("\0")
    )
    manifests = sorted(
        path
        for path in paths
        if Path(path).name == "requirements.lock"
        or (
            Path(path).name.endswith(".txt")
            and (
                Path(path).name.startswith("requirements")
                or Path(path).name.endswith("-requirements.txt")
            )
        )
    )
    if not manifests:
        raise RuntimeError("No tracked Python dependency manifests found")
    output = ROOT / "data/security-audit/python"
    output.mkdir(parents=True, exist_ok=True)
    environment = dict(os.environ, MACOSX_DEPLOYMENT_TARGET="14.0")
    failed = False
    for index, manifest in enumerate(manifests):
        resolved = output / f"{index}-resolved.txt"
        report = output / f"{index}-audit.json"
        # Resolve metadata for the supported Apple Silicon runtime without
        # installing model engines, weights, or a Python interpreter.
        subprocess.run(
            [
                "uv",
                "pip",
                "compile",
                manifest,
                "--python-version",
                "3.12",
                "--python-platform",
                "aarch64-apple-darwin",
                "--no-python-downloads",
                "--output-file",
                str(resolved),
                "--quiet",
            ],
            cwd=ROOT,
            env=environment,
            check=True,
            timeout=180,
        )
        result = subprocess.run(
            [
                sys.executable,
                "-m",
                "pip_audit",
                "--disable-pip",
                "--no-deps",
                "--strict",
                "-r",
                str(resolved),
                "--format",
                "json",
                "--output",
                str(report),
            ],
            cwd=ROOT,
            check=False,
            timeout=180,
        )
        audit = json.loads(report.read_text())
        print(
            json.dumps(
                {
                    "manifest": manifest,
                    "packages": len(audit["dependencies"]),
                    "vulnerabilities": sum(
                        len(p.get("vulns", [])) for p in audit["dependencies"]
                    ),
                    "exit_code": result.returncode,
                }
            ),
            flush=True,
        )
        failed = failed or result.returncode != 0
    return int(failed)


if __name__ == "__main__":
    sys.exit(main())
