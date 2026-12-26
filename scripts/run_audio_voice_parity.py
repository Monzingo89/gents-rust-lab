#!/usr/bin/env python3
"""Owner-invoked read-only model comparison in the existing CPU sandbox."""

import json
from pathlib import Path

from _bootstrap import ROOT

from service.audio_trials import environment, run_program


def main():
    source = ROOT / "data/model-quarantine/piper-ljspeech-training"
    work = source / "conversion-attempt"
    output = work / "voice-parity"
    if output.exists():
        raise ValueError("existing parity probe; do not overwrite")
    audio = json.loads((ROOT / "config/media.local.json").read_text())["profiles"][
        "audio"
    ]
    modelroot = ROOT / audio["root"]
    entry = next(f for f in audio["files"] if f["path"].endswith(".onnx"))
    onnx = modelroot / entry["path"]
    config = Path(str(onnx) + ".json")
    profile = (
        (work / "sandbox.sb").read_text()
        + "(allow file-read* (subpath "
        + json.dumps(str(modelroot))
        + "))"
    )
    imports = "from extensions.audio_voice_parity_probe import parity\n"
    program = f"result=parity(Path({str(source)!r}),Path({str(output)!r}),Path({str(onnx)!r}),Path({str(config)!r}),{entry['sha256']!r})\nprint(json.dumps(result),flush=True)\n"
    env = environment(work, cache_home=True)
    exit_code = run_program(
        ROOT,
        work,
        modules=["helpers.integrity", "extensions.audio_voice_parity_probe"],
        code=program,
        imports=imports,
        program_name="voice-parity-probe.py",
        log_name="voice-parity.log",
        profile=profile,
        cpu_seconds=120,
        timeout=180,
        environment=env,
    )
    print(json.dumps({"exit_code": exit_code, "admitted": False}))


if __name__ == "__main__":
    main()
