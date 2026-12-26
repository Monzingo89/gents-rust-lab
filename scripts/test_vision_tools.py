import hashlib
import json
import os
import signal
import struct
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path
from unittest.mock import patch

import _bootstrap  # noqa: F401 - resolve first-party packages for direct commands

from extensions.vision_tools import LlamaCppVisionBackend, observation, profiles


class VisionTools(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name).resolve()
        self.work = self.root / "workspace"
        self.work.mkdir()
        (self.root / "models").mkdir()
        (self.root / "config").mkdir()
        for name in ["base.gguf", "projector.gguf"]:
            (self.root / "models" / name).write_bytes(
                b"mock weights; no inference in unit tests"
            )
        (self.root / "config/vision.local.json").write_text(
            json.dumps(
                {
                    "model_id": "fixture-vision",
                    "model": "base.gguf",
                    "projector": "projector.gguf",
                }
            )
        )
        self.image = self.work / "page.png"
        self.image.write_bytes(
            b"\x89PNG\r\n\x1a\n"
            + b"\x00\x00\x00\x0dIHDR"
            + struct.pack(">II", 1200, 800)
        )
        self.jpeg = self.work / "source.jpeg"
        self.jpeg.write_bytes(
            b"\xff\xd8\xff\xc0\x00\x11\x08\x00\x32\x00\x4b\x01\x01\x11\x00"
            + b"\xff\xd9"
        )
        self.binary = patch(
            "extensions.vision_tools.shutil.which",
            return_value="/trusted/llama-mtmd-cli",
        )
        self.binary.start()

    def tearDown(self):
        self.binary.stop()
        self.temp.cleanup()

    def prepare(self, **arguments):
        return LlamaCppVisionBackend().prepare(
            self.root,
            self.work,
            {"paths": ["page.png"], "question": "Review visible layout", **arguments},
        )

    def test_inputs_are_hash_bound_and_model_files_are_explicit_reads(self):
        invocation = self.prepare()
        self.assertEqual(invocation.model_id, "fixture-vision")
        self.assertEqual(invocation.images[0]["width"], 1200)
        self.assertEqual(len(invocation.images[0]["sha256"]), 64)
        self.assertEqual(
            invocation.read_files,
            [self.root / "models/base.gguf", self.root / "models/projector.gguf"],
        )
        self.assertEqual(
            invocation.argv[invocation.argv.index("--image") + 1], str(self.image)
        )
        self.assertNotIn("--log-disable", invocation.argv)
        result = observation(
            invocation, "<think>hidden scratchpad</think> Visible panels.", 25
        )
        self.assertEqual(result["observation"], "Visible panels.")
        self.assertIsNone(result["usage"]["output"])
        self.assertIn("not final task QA", result["authority"])
        with self.assertRaises(ValueError):
            observation(invocation, "<think>unfinished private scratchpad", 25)

    def test_jpeg_uploads_are_accepted_for_local_visual_review(self):
        invocation = LlamaCppVisionBackend().prepare(
            self.root,
            self.work,
            {
                "paths": ["source.jpeg"],
                "question": "Review visible layout",
                "expected_sha256": {
                    "source.jpeg": hashlib.sha256(self.jpeg.read_bytes()).hexdigest()
                },
            },
        )
        self.assertEqual(invocation.images[0]["width"], 75)
        self.assertEqual(invocation.images[0]["height"], 50)

    def test_traversal_symlinks_and_unbounded_requests_are_rejected(self):
        invalid_requests: list[dict[str, object]] = [
            {"paths": ["../outside.png"]},
            {"paths": [str(self.image)]},
            {"paths": ["page.png", "page.png"]},
            {"max_tokens": 1025},
            {"question": ""},
        ]
        for arguments in invalid_requests:
            with self.assertRaises(ValueError):
                self.prepare(**arguments)
        (self.work / "alias.png").symlink_to(self.image)
        with self.assertRaises(ValueError):
            self.prepare(paths=["alias.png"])
        self.image.write_bytes(
            b"\x89PNG\r\n\x1a\n"
            + b"\x00\x00\x00\x0dIHDR"
            + struct.pack(">II", 100000, 100000)
        )
        with self.assertRaises(ValueError):
            self.prepare()

    def test_missing_projector_never_attempts_network_or_implicit_download(self):
        (self.root / "models/projector.gguf").unlink()
        with self.assertRaises(ValueError):
            self.prepare()

    def test_explicit_profile_choice_and_pinned_images_preserve_legacy_default(self):
        path = self.root / "config/vision.local.json"
        legacy = json.loads(path.read_text())
        for name in ["alternate.gguf", "alternate-projector.gguf"]:
            (self.root / "models" / name).write_bytes(b"second fixture, no inference")
        alternate = {
            **legacy,
            "model_id": "another actual configured choice",
            "model": "alternate.gguf",
            "projector": "alternate-projector.gguf",
        }
        path.write_text(
            json.dumps(
                {
                    "version": 1,
                    "default_model_id": "first",
                    "profiles": {"first": legacy, "second": alternate},
                }
            )
        )
        self.assertEqual(self.prepare().profile_id, "first")
        sha = hashlib.sha256(self.image.read_bytes()).hexdigest()
        invocation = self.prepare(model_id="second", expected_sha256={"page.png": sha})
        self.assertEqual(invocation.profile_id, "second")
        self.assertEqual(
            invocation.argv[invocation.argv.index("-m") + 1],
            str(self.root / "models/alternate.gguf"),
        )
        self.assertEqual(
            invocation.argv[invocation.argv.index("--mmproj") + 1],
            str(self.root / "models/alternate-projector.gguf"),
        )
        discovered = profiles(self.root)
        self.assertEqual(
            [p["model_id"] for p in discovered["profiles"]], ["first", "second"]
        )
        self.assertFalse(discovered["loads_models"])
        self.assertFalse(discovered["execution_authorized"])
        self.assertEqual(invocation.model_id, alternate["model_id"])
        self.assertEqual(
            invocation.profile_sha256, hashlib.sha256(path.read_bytes()).hexdigest()
        )
        invalid_profiles: list[dict[str, object]] = [
            {"model_id": "unknown"},
            {"expected_sha256": {"page.png": "a" * 64}},
            {"expected_sha256": {"other.png": sha}},
        ]
        for arguments in invalid_profiles:
            with self.assertRaises(ValueError):
                self.prepare(**arguments)

    @unittest.skipUnless(os.name == "posix", "owned POSIX process groups")
    def test_broker_parent_death_stops_only_its_owned_vision_process_group(self):
        pidfile = self.work / "controlled-child.pid"
        child = "import os,sys,time;open(sys.argv[1],'w').write(str(os.getpid()));time.sleep(30)"
        broker = "import sys;sys.path.insert(0,sys.argv[1]);from service.company_tools import memory_command;memory_command([sys.executable,'-I','-S','-c',sys.argv[3],sys.argv[2]],sys.argv[4],{'PATH':'/usr/bin:/bin'},timeout=20)"
        process = subprocess.Popen(
            [
                sys.executable,
                "-I",
                "-S",
                "-c",
                broker,
                str(Path(__file__).resolve().parents[1]),
                str(pidfile),
                child,
                str(self.work),
            ],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        pid = None
        try:
            deadline = time.monotonic() + 5
            while not pidfile.is_file() and time.monotonic() < deadline:
                if process.poll() is not None:
                    self.fail("controlled broker failed before child startup")
                time.sleep(0.02)
            self.assertTrue(pidfile.is_file())
            pid = int(pidfile.read_text())
            # The child's start precedes the private watchdog handshake.
            # Inspect the actual watchdog child before killing its parent.
            ready = False
            while time.monotonic() < deadline:
                observed = subprocess.run(
                    ["/bin/ps", "-axo", "pid=,ppid="],
                    capture_output=True,
                    text=True,
                    check=True,
                ).stdout
                ready = any(
                    len(parts) == 2
                    and parts[1] == str(process.pid)
                    and parts[0] != str(pid)
                    for parts in (line.split() for line in observed.splitlines())
                )
                if ready:
                    break
                time.sleep(0.02)
            self.assertTrue(ready, "owned watchdog was not observed")
            process.kill()
            process.wait(timeout=5)
            stopped = False
            while time.monotonic() < deadline:
                state = subprocess.run(
                    ["/bin/ps", "-p", str(pid), "-o", "stat="],
                    capture_output=True,
                    text=True,
                    check=False,
                ).stdout.strip()
                stopped = not state or state.startswith("Z")
                if stopped:
                    break
                time.sleep(0.02)
            self.assertTrue(
                stopped, "broker death left its owned vision process running"
            )
        finally:
            if process.poll() is None:
                process.kill()
                process.wait(timeout=5)
            if pid:
                try:
                    os.killpg(pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass


if __name__ == "__main__":
    unittest.main()
