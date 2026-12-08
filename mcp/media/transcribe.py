"""Owned offline ASR worker. Host paths/model pins never come from model text."""

import importlib
import json
import math
import resource
import subprocess
import sys
import time
from typing import Any


def normalize(
    result: dict[str, Any], start_ms: int, observed_ms: int
) -> dict[str, list[dict[str, int | str]]]:
    segments: list[dict[str, int | str]] = []
    raw = result.get("segments")
    if not isinstance(raw, list) or len(raw) > 10000:
        raise ValueError("bounded model segments required")
    previous = 0
    for segment in raw:
        if not isinstance(segment, dict):
            raise TypeError("model segment must be an object")
        text = segment.get("text")
        start, end = segment.get("start"), segment.get("end")
        if (
            not isinstance(start, (float, int))
            or not isinstance(end, (float, int))
            or isinstance(start, bool)
            or isinstance(end, bool)
            or not math.isfinite(start)
            or not math.isfinite(end)
            or not isinstance(text, str)
            or not text.strip()
            or len(text.encode()) > 2048
        ):
            raise ValueError("invalid model text/timestamps")
        first, last = round(start * 1000), round(end * 1000)
        # Whisper timestamp tokens have 20 ms resolution. Disclose the small
        # endpoint adjustment rather than asserting speech after decoded EOF.
        if first < previous or last <= first or last > observed_ms + 20:
            raise ValueError("model timestamps exceed actual decoded audio")
        last = min(last, observed_ms)
        if last <= first:
            raise ValueError("model cue lies outside decoded audio")
        segments.append(
            {
                "start_ms": start_ms + first,
                "end_ms": start_ms + last,
                "text": text.strip(),
            }
        )
        previous = first
    if not segments:
        raise ValueError("no speech text produced")
    return {"segments": segments}


def run(packet):
    started = time.monotonic()

    def emit(stage):
        print(
            json.dumps(
                {
                    "event": stage,
                    "elapsed_ms": round((time.monotonic() - started) * 1000),
                }
            ),
            flush=True,
        )

    for kind, value in (
        (resource.RLIMIT_CORE, 0),
        (resource.RLIMIT_CPU, 150),
        (resource.RLIMIT_FSIZE, 8 * 1024 * 1024),
        (resource.RLIMIT_NOFILE, 128),
    ):
        resource.setrlimit(kind, (value, value))
    emit("decode_started")
    decoded = subprocess.run(
        [
            packet["ffmpeg"],
            "-v",
            "error",
            "-nostdin",
            "-threads",
            "2",
            "-protocol_whitelist",
            "file,pipe",
            "-ss",
            str(packet["start_ms"] / 1000),
            "-i",
            packet["input"],
            "-t",
            str(packet["duration_ms"] / 1000),
            "-f",
            "s16le",
            "-ac",
            "1",
            "-acodec",
            "pcm_s16le",
            "-ar",
            "16000",
            "pipe:1",
        ],
        capture_output=True,
        timeout=45,
        check=False,
    )
    if decoded.returncode or not 3200 <= len(decoded.stdout) <= 16000 * 2 * 180:
        raise ValueError("local audio decode unavailable or outside bounds")
    emit("model_loading")
    numpy = importlib.import_module("numpy")
    torch = importlib.import_module("torch")
    whisper = importlib.import_module("whisper")
    torch.set_num_threads(2)
    audio = (
        numpy.frombuffer(decoded.stdout, dtype=numpy.int16).astype(numpy.float32)
        / 32768.0
    )
    observed_ms = round(len(audio) * 1000 / 16000)
    model = whisper.load_model(packet["model"], device="cpu")
    emit("inference_started")
    result = model.transcribe(
        audio,
        language=packet.get("language"),
        task="transcribe",
        fp16=False,
        verbose=None,
        temperature=0.0,
    )
    emit("inference_completed")
    transcript = normalize(result, packet["start_ms"], observed_ms)
    return {
        "transcript": transcript,
        "decoded_audio_ms": observed_ms,
        "sample_rate": 16000,
        "channels": 1,
        "language": result.get("language"),
        "timestamp_estimates": True,
        "endpoint_tolerance_ms": 20,
        "peak_worker_resident_bytes": resource.getrusage(
            resource.RUSAGE_SELF
        ).ru_maxrss,
        "elapsed_ms": round((time.monotonic() - started) * 1000),
    }


if __name__ == "__main__":
    try:
        response = {"ok": True, "result": run(json.load(sys.stdin))}
    except (
        TypeError,
        ValueError,
        OSError,
        RuntimeError,
        subprocess.SubprocessError,
        ImportError,
    ):
        response = {"ok": False, "error": "local_decode_or_transcription_failed"}
    print(json.dumps(response), flush=True)
