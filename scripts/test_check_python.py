"""Checker coverage and real-source aliases; no check rule is disabled."""

import sys
import tempfile
import unittest
from pathlib import Path

from check_python import ALIASES, mypy_groups, prepare_aliases, python_for


class CheckConfigurationTests(unittest.TestCase):
    def test_every_target_has_one_group_and_duplicate_fixture_names_stay_separate(self):
        files = [
            "scripts/gents.py",
            "extensions/audio_voice_parity_probe.py",
            "mcp/media/worker.py",
            "scripts/fixtures/one/acceptance.py",
            "scripts/fixtures/two/acceptance.py",
            "docs/evidence/candidate.py",
        ]
        groups = mypy_groups(files)
        self.assertCountEqual(
            [file for _, _, targets in groups for file in targets], files
        )
        self.assertEqual(groups[1][2], files[1:3])
        self.assertTrue(all(len(targets) == 1 for _, _, targets in groups[2:]))

    def test_analysis_aliases_follow_current_source_and_do_not_overwrite_other_files(
        self,
    ):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            for source in ALIASES.values():
                path = root / source
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text("value = 1\n")
            folder = prepare_aliases(root)
            self.assertEqual(prepare_aliases(root), folder)
            for name, source in ALIASES.items():
                (root / source).write_text("value = 2\n")
                self.assertEqual((folder / name).read_text(), "value = 2\n")
            alias = folder / "candidate.py"
            alias.unlink()
            alias.write_text("owner file\n")
            with self.assertRaises(ValueError):
                prepare_aliases(root)
            self.assertEqual(alias.read_text(), "owner file\n")

    def test_interpreter_keeps_its_virtual_environment_path(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            python = python_for(root, ".venv")
            python.parent.mkdir(parents=True)
            python.symlink_to(sys.executable)
            self.assertEqual(python_for(root, ".venv"), python)
            self.assertNotEqual(python, python.resolve())
