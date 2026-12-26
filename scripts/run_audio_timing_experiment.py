#!/usr/bin/env python3
"""Owner-invoked, CPU-only sandbox for a fixed speech weight experiment."""

import json

from _bootstrap import ROOT

from service.audio_trials import environment, run_program


def main():
    source = ROOT / "data/model-quarantine/piper-ljspeech-training"
    dataset = ROOT / "data/weight-experiments/audio-paired-v1/paired"
    work = source / "conversion-attempt"
    output = work / "timing-experiment-v1"
    if output.exists():
        raise ValueError("existing experiment; do not overwrite")
    protocol = json.loads(
        (ROOT / "config/audio-weight-timing-experiment.json").read_text()
    )
    profile = (
        (work / "sandbox.sb").read_text()
        + "(allow file-read* (subpath "
        + json.dumps(str(dataset))
        + "))"
    )
    imports = "from extensions.audio_timing_experiment import run\n"
    program = f"run(Path({str(source)!r}),Path({str(dataset)!r}),Path({str(output)!r}),json.loads({json.dumps(protocol)!r}))\n"
    (work / "timing-experiment-v1.sb").write_text(profile)
    env = environment(work, cache_home=True)
    exit_code = run_program(
        ROOT,
        work,
        modules=[
            "helpers.integrity",
            "extensions.audio_monotonic_alignment",
            "extensions.audio_timing_experiment",
        ],
        code=program,
        imports=imports,
        program_name="timing-experiment-v1.py",
        log_name="timing-experiment-v1.log",
        profile=profile,
        cpu_seconds=600,
        timeout=900,
        environment=env,
    )
    print(json.dumps({"exit_code": exit_code, "promoted": False}))


if __name__ == "__main__":
    main()
