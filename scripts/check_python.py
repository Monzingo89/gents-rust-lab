"""Reproduce first-party Python checks without importing or starting model code."""

import json
import os
import subprocess
import uuid
from pathlib import Path

import _bootstrap  # noqa: F401 - resolve first-party packages for direct commands

from helpers.check_runner import run_check

ROOT = Path(__file__).resolve().parents[1]
# These scripts use the installed audio/media backend rather than MLX-LM's
# interpreter. Other root scripts use inference/document dependencies.
MEDIA = {
    "extensions/audio_checkpoint_conversion.py",
    "extensions/audio_monotonic_alignment.py",
    "extensions/audio_reconstruction_probe.py",
    "extensions/audio_timing_experiment.py",
    "extensions/audio_timing_gate.py",
    "extensions/audio_timing_synthesis.py",
    "extensions/audio_voice_parity_probe.py",
    "extensions/audio_weight_interpolation.py",
    "mcp/media/transcribe.py",
    "mcp/media/worker.py",
    "scripts/acquire_audio_training_checkpoint.py",
    "scripts/audio_inspect_interop.py",
    "scripts/convert_audio_checkpoint_sandboxed.py",
    "extensions/audio_dataset.py",
    "scripts/run_audio_reconstruction.py",
    "scripts/run_audio_timing_experiment.py",
    "scripts/run_audio_timing_synthesis.py",
    "scripts/run_audio_voice_parity.py",
    "scripts/run_audio_weight_interpolation.py",
    "scripts/test_audio_checkpoint_conversion.py",
    "scripts/test_audio_monotonic_alignment.py",
    "scripts/test_audio_timing_gate.py",
    "scripts/test_audio_weight_dataset.py",
}
ALIASES = {
    "candidate.py": "docs/evidence/python-review-candidate-2026-11-15.py",
    "showcase_observer.py": "service/showcase_observer.py",
    "showcase_observer_company_tests.py": "scripts/fixtures/showcase-observer/company_tests.py",
}


def prepare_aliases(root):
    """Resolve actual sandbox fixture module names to their tracked source."""
    folder = root / ".python-analysis"
    if folder.is_symlink():
        raise ValueError("Python analysis directory must not be a symlink")
    folder.mkdir(mode=0o700, exist_ok=True)
    for name, source in ALIASES.items():
        target, alias = root / source, folder / name
        if not target.is_file() or target.is_symlink():
            raise ValueError(
                "Python analysis alias needs its actual first-party source"
            )
        if alias.is_symlink() and alias.resolve() == target.resolve():
            continue
        if alias.exists() or alias.is_symlink():
            raise ValueError(
                "Existing Python analysis alias differs; refusing to overwrite"
            )
        alias.symlink_to(os.path.relpath(target, folder))
    return folder


def python_for(root, environment):
    # Resolving the executable symlink would select the base interpreter and
    # lose the virtual environment's installed runtime dependencies.
    return root / environment / "bin/python"


def python_files(root):
    names = (
        subprocess.check_output(
            ["git", "ls-files", "-co", "--exclude-standard", "-z"], cwd=root
        )
        .decode()
        .split("\0")
    )
    return sorted(
        {
            name
            for name in names
            if name.endswith(".py")
            and not name.startswith("src-tauri/vendor/")
            and (root / name).is_file()
        }
    )


def mypy_groups(files):
    media = [name for name in files if name in MEDIA]
    main = [
        name
        for name in files
        if Path(name).parent
        in {
            Path("scripts"),
            Path("helpers"),
            Path("repository"),
            Path("service"),
            Path("extensions"),
        }
        and name not in MEDIA
    ]
    standalone = [name for name in files if name not in media and name not in main]
    return [("inference", ".venv-inference", main), ("media", ".venv-media", media)] + [
        (f"fixture-{index}", ".venv-inference", [name])
        for index, name in enumerate(standalone)
    ]


def main():
    if os.name != "posix":
        raise SystemExit("These owned-process checks currently support macOS/Linux")
    prepare_aliases(ROOT)
    tools = python_for(ROOT, ".venv")
    for environment in (".venv", ".venv-inference", ".venv-media"):
        if not python_for(ROOT, environment).is_file():
            raise SystemExit(
                f"Missing {environment}; see config/python-check-requirements.txt and runtime setup"
            )
    files = python_files(ROOT)
    groups = mypy_groups(files)
    checks = [
        ("ruff", [str(tools), "-m", "ruff", "check", *files]),
        ("format", [str(tools), "-m", "ruff", "format", "--check", *files]),
        (
            "pyright",
            [
                str(tools),
                "-m",
                "pyright",
                "--project",
                str(ROOT / "pyrightconfig.json"),
                "--pythonpath",
                str(tools),
                *files,
            ],
        ),
    ]
    for name, environment, targets in groups:
        if targets:
            checks.append(
                (
                    "mypy-" + name,
                    [
                        str(tools),
                        "-m",
                        "mypy",
                        "--python-version",
                        "3.12",
                        "--follow-untyped-imports",
                        "--check-untyped-defs",
                        "--explicit-package-bases",
                        "--python-executable",
                        str(python_for(ROOT, environment)),
                        *targets,
                    ],
                )
            )
    folder = ROOT / "data/python-checks" / str(uuid.uuid4())
    folder.mkdir(parents=True, mode=0o700)
    env = {
        key: value
        for key, value in os.environ.items()
        if key in {"PATH", "HOME", "USER", "TMPDIR", "LANG"}
    }
    env["MYPYPATH"] = os.pathsep.join(
        (str(ROOT), str(ROOT / "scripts"), str(ROOT / ".python-analysis"))
    )
    results = []
    for name, command in checks:
        result = run_check(name, command, 180, folder, env)
        results.append(result)
        print(
            f"{name}: {'PASS' if result['passed'] else 'FAIL'} · {folder / result['log']}",
            flush=True,
        )
    passed = all(result["passed"] for result in results)
    (folder / "report.json").write_text(
        json.dumps(
            {
                "scope": "First-party static checks; no task/model execution",
                "python_files": len(files),
                "passed": passed,
                "checks": results,
            },
            indent=2,
        )
        + "\n"
    )
    print(folder / "report.json")
    return 0 if passed else 1


if __name__ == "__main__":
    raise SystemExit(main())
