#!/usr/bin/env python3
"""Replay native synthesis through the CPU-only experiment sandbox."""

import json

from _bootstrap import ROOT

from service.audio_trials import environment, run_program


def main():
    source = ROOT / "data/model-quarantine/piper-ljspeech-training"
    dataset = ROOT / "data/weight-experiments/audio-paired-v1/paired"
    work = source / "conversion-attempt"
    output = work / "timing-experiment-v1/synthesis"
    if output.exists():
        raise ValueError("existing synthesis; do not overwrite")
    imports = "from extensions.audio_timing_synthesis import synthesize\n"
    program = f"synthesize(Path({str(source)!r}),Path({str(dataset)!r}),Path({str(output)!r}))\n"
    env = environment(work, cache_home=False)
    exit_code = run_program(
        ROOT,
        work,
        modules=["helpers.integrity", "extensions.audio_timing_synthesis"],
        code=program,
        imports=imports,
        program_name="timing-synthesis-v1.py",
        log_name="timing-synthesis-v1.log",
        profile=(work / "timing-experiment-v1.sb").read_text(),
        cpu_seconds=180,
        timeout=240,
        environment=env,
    )
    print(json.dumps({"exit_code": exit_code}))


if __name__ == "__main__":
    main()
