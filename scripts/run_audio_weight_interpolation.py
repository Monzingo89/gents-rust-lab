#!/usr/bin/env python3
"""Run a validation-only weight-space search in the CPU experiment sandbox."""

import json

from _bootstrap import ROOT

from service.audio_trials import environment, run_program


def main():
    source = ROOT / "data/model-quarantine/piper-ljspeech-training"
    dataset = ROOT / "data/weight-experiments/audio-paired-v1/paired"
    work = source / "conversion-attempt"
    output = work / "timing-interpolation-v1"
    if output.exists():
        raise ValueError("existing experiment; do not overwrite")
    imports = "from extensions.audio_weight_interpolation import interpolate\n"
    program = f"interpolate(Path({str(source)!r}),Path({str(dataset)!r}),Path({str(output)!r}))\n"
    env = environment(work, cache_home=False)
    exit_code = run_program(
        ROOT,
        work,
        modules=[
            "helpers.integrity",
            "extensions.audio_timing_gate",
            "extensions.audio_weight_interpolation",
        ],
        code=program,
        imports=imports,
        program_name="timing-interpolation-v1.py",
        log_name="timing-interpolation-v1.log",
        profile=(work / "timing-experiment-v1.sb").read_text(),
        cpu_seconds=120,
        timeout=180,
        environment=env,
    )
    print(json.dumps({"exit_code": exit_code}))


if __name__ == "__main__":
    main()
