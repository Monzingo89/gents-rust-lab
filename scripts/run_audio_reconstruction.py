#!/usr/bin/env python3
"""Run the fixed reconstruction probe inside the established CPU-only sandbox."""

import json

from _bootstrap import ROOT

from service.audio_trials import environment, run_program


def main():
    source = ROOT / "data/model-quarantine/piper-ljspeech-training"
    work = source / "conversion-attempt"
    config = json.loads((ROOT / "config/audio-training-source.json").read_text())
    output = work / "reconstruction"
    if output.exists():
        raise ValueError("inspect existing reconstruction; no overwrite")
    profile = (work / "sandbox.sb").read_text()
    imports = "from extensions.audio_checkpoint_conversion import load_restricted\nfrom extensions.audio_reconstruction_probe import reconstruct\n"
    program = f"result=reconstruct(Path({str(source)!r}),Path({str(output)!r}),{config['checkpoint']['sha256']!r},load_restricted)\n"
    program += "print(json.dumps({k:v for k,v in result.items() if k!='architecture'}),flush=True)\n"
    env = environment(work, cache_home=True)
    exit_code = run_program(
        ROOT,
        work,
        modules=[
            "extensions.audio_checkpoint_conversion",
            "extensions.audio_reconstruction_probe",
        ],
        code=program,
        imports=imports,
        program_name="reconstruction-probe.py",
        log_name="reconstruction.log",
        profile=profile,
        cpu_seconds=120,
        timeout=180,
        environment=env,
    )
    print(json.dumps({"exit_code": exit_code, "admitted": False}))


if __name__ == "__main__":
    main()
