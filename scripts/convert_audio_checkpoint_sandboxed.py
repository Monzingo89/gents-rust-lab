#!/usr/bin/env python3
"""Run the reviewed checkpoint converter with no network or private-file access."""

import json

from _bootstrap import ROOT

from service.audio_trials import environment, run_program


def main():
    source = ROOT / "data/model-quarantine/piper-ljspeech-training"
    config = json.loads((ROOT / "config/audio-training-source.json").read_text())
    checkpoint = source / config["checkpoint"]["name"]
    if not (source / "acquisition.json").is_file():
        raise ValueError("pinned acquisition not complete")
    work = source / "conversion-attempt"
    work.mkdir(exist_ok=False)
    python = ROOT / ".venv-media/bin/python"
    executable = python.resolve()
    base = executable.parent.parent
    q = lambda p: json.dumps(str(p))
    profile = "(version 1)(deny default)(allow sysctl-read)(allow file-read-metadata)(allow mach-lookup)"
    profile += '(allow file-read* (literal "/") (subpath "/System") (subpath "/usr/lib") (subpath "/private/var/db/dyld") (literal "/dev/null") (literal "/dev/random") (literal "/dev/urandom")'
    profile += (
        "".join("(subpath " + q(p) + ")" for p in [ROOT / ".venv-media", base, source])
        + ")"
    )
    profile += "(allow file-write* (subpath " + q(work) + ')(literal "/dev/null"))'
    profile += (
        "(allow process-exec (literal "
        + q(python)
        + ")(literal "
        + q(executable)
        + "))"
    )
    imports = "import torch\ntorch.set_num_threads(2)\nfrom extensions.audio_checkpoint_conversion import convert\n"
    program = f"result=convert(Path({str(checkpoint)!r}),Path({str(work / 'converted')!r}),{config['checkpoint']['sha256']!r})\n"
    program += "print(json.dumps({k:v for k,v in result.items() if k!='tensor_inventory'}),flush=True)\n"
    (work / "sandbox.sb").write_text(profile)
    env = environment(work, cache_home=True)
    exit_code = run_program(
        ROOT,
        work,
        modules=["extensions.audio_checkpoint_conversion"],
        code=program,
        imports=imports,
        program_name="converter.py",
        log_name="conversion.log",
        profile=profile,
        cpu_seconds=120,
        timeout=180,
        environment=env,
    )
    print(
        json.dumps(
            {
                "exit_code": exit_code,
                "log": str(work / "conversion.log"),
                "admitted": False,
            }
        )
    )


if __name__ == "__main__":
    main()
