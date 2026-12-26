"""Exercise real isolated imports and retained source identities without models."""

import hashlib
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from _bootstrap import ROOT

from helpers.python_sources import stage_sources


class PythonSourcesTests(unittest.TestCase):
    def test_bootstrap_prefers_host_packages_over_command_directory(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            commands = root / "scripts"
            commands.mkdir()
            (root / "service").mkdir()
            (root / "service/__init__.py").write_text("origin = 'host'\n")
            (commands / "service.py").write_text("origin = 'command'\n")
            (commands / "_bootstrap.py").write_bytes(
                (ROOT / "scripts/_bootstrap.py").read_bytes()
            )
            code = """import sys
sys.path[:0] = sys.argv[1:3]
import _bootstrap, service
assert service.origin == 'host'
assert sys.path[0] == sys.argv[2]
"""
            subprocess.run(
                [sys.executable, "-I", "-S", "-c", code, str(commands), str(root)],
                cwd=root,
                check=True,
                timeout=10,
            )

    def test_isolated_worker_uses_exact_dependencies_without_repository_imports(self):
        with tempfile.TemporaryDirectory() as directory:
            work = Path(directory)
            sources = stage_sources(
                ROOT, work, ["helpers.integrity", "extensions.audio_timing_gate"]
            )
            manifest = json.loads((sources / "sources.json").read_text())
            for name, digest in manifest.items():
                self.assertEqual(
                    hashlib.sha256((ROOT / name).read_bytes()).hexdigest(), digest
                )
                self.assertEqual(
                    (sources / name).read_bytes(), (ROOT / name).read_bytes()
                )
            code = f"""import sys
sys.path.insert(0, {str(sources)!r})
from pathlib import Path
from helpers.integrity import file_sha256
from extensions.audio_timing_gate import compare_timing
assert {str(ROOT)!r} not in sys.path
assert {str(ROOT / "scripts")!r} not in sys.path
import helpers, extensions
assert Path(helpers.__file__).parent == Path({str(sources / "helpers")!r})
assert Path(extensions.__file__).parent == Path({str(sources / "extensions")!r})
assert file_sha256(Path({str(sources / "helpers/integrity.py")!r})) == {manifest["helpers/integrity.py"]!r}
case = [dict(id='one', reference_seconds=1, predicted_seconds=2)]
assert compare_timing(case, case)['production_qualified'] is False
"""
            subprocess.run(
                [sys.executable, "-I", "-c", code], cwd=work, check=True, timeout=10
            )

    def test_missing_or_linked_dependency_cannot_create_a_partial_bundle(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "work").mkdir()
            (root / "helper.py").symlink_to(ROOT / "helpers/integrity.py")
            for modules in [["helper"], ["absent"], ["../helper"]]:
                with (
                    self.subTest(modules=modules),
                    self.assertRaises((ValueError, FileNotFoundError)),
                ):
                    stage_sources(root, root / "work", modules)
            self.assertEqual(list((root / "work").iterdir()), [])
