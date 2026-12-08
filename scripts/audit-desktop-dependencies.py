#!/usr/bin/env python3
"""Verify reviewed dependency sources and audit the desktop without exceptions."""

import hashlib
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def verify_backports(root=ROOT):
    vendor = root / "src-tauri/vendor"
    pins = json.loads((vendor / "provenance.json").read_text())
    for name, pin in pins.items():
        base = vendor / name
        expected = {**pin["original_sha256"], **pin["modified_sha256"]}
        actual = {
            str(p.relative_to(base)): p
            for p in base.rglob("*")
            if p.is_file() and p.name not in ("Cargo.lock",)
        }
        if set(actual) != set(expected):
            raise ValueError("unexpected vendored file inventory: " + name)
        for relative, path in actual.items():
            if (
                path.is_symlink()
                or hashlib.sha256(path.read_bytes()).hexdigest() != expected[relative]
            ):
                raise ValueError(
                    "vendored source hash mismatch: " + name + "/" + relative
                )
    manifest = (root / "src-tauri/Cargo.toml").read_text()
    for name in ("serde_with-3.25.0",):
        if "vendor/" + name not in manifest:
            raise ValueError("backport not patched into desktop graph")


def main():
    verify_backports()
    result = subprocess.run(
        [
            "cargo",
            "audit",
            "--deny",
            "warnings",
            "--file",
            str(ROOT / "src-tauri/Cargo.lock"),
            "--json",
        ],
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode:
        print(
            "Desktop dependency audit failed; inspect cargo audit output locally.",
            file=sys.stderr,
        )
        return result.returncode
    audit = json.loads(result.stdout)
    print(
        json.dumps(
            {
                "status": "PASS",
                "vulnerabilities": audit["vulnerabilities"]["count"],
                "backport_source_verified": True,
                "version_advisory_exception": None,
                "other_advisories_ignored": False,
            }
        )
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
