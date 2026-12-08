"""Pure timestamp-boundary fixtures; no model import or inference."""

import importlib.util
import unittest
from pathlib import Path

SPEC = importlib.util.spec_from_file_location(
    "native_transcription",
    Path(__file__).resolve().parents[1] / "mcp/media/transcribe.py",
)
assert SPEC and SPEC.loader
WORKER = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(WORKER)


class TranscriptionTests(unittest.TestCase):
    def test_offset_and_disclosed_quantization_tolerance(self):
        value = WORKER.normalize(
            {"segments": [{"start": 0.02, "end": 1.02, "text": " spoken words "}]},
            10000,
            1000,
        )
        self.assertEqual(
            value,
            {
                "segments": [
                    {"start_ms": 10020, "end_ms": 11000, "text": "spoken words"}
                ]
            },
        )

    def test_bad_timestamps_text_and_segment_shapes_are_rejected(self):
        cases = [
            None,
            {},
            {"start": True, "end": 1, "text": "word"},
            {"start": 0, "end": float("nan"), "text": "word"},
            {"start": -1, "end": 1, "text": "word"},
            {"start": 0, "end": 1.021, "text": "word"},
            {"start": 1, "end": 1.01, "text": "outside decoded EOF"},
            {"start": 0, "end": 1, "text": " "},
            {"start": 0, "end": 1, "text": "x" * 2049},
        ]
        for segment in cases:
            with (
                self.subTest(segment=segment),
                self.assertRaises((ValueError, TypeError)),
            ):
                WORKER.normalize({"segments": [segment]}, 0, 1000)
        with self.assertRaises(ValueError):
            WORKER.normalize({"segments": []}, 0, 1000)
        with self.assertRaises(ValueError):
            WORKER.normalize(
                {
                    "segments": [
                        {"start": 0.5, "end": 0.9, "text": "one"},
                        {"start": 0.4, "end": 0.9, "text": "reversed"},
                    ]
                },
                0,
                1000,
            )


if __name__ == "__main__":
    unittest.main()
