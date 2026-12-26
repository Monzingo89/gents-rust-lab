"""Check supervision contracts; mocked diagnostics are not task execution."""

import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import Mock, patch

import _bootstrap  # noqa: F401 - resolve root packages for direct execution

from helpers import process_groups
from helpers.check_runner import run_check
from service import local_trial


class CheckRunnerTests(unittest.TestCase):
    def test_trial_helpers_remain_the_shared_public_helpers(self):
        self.assertIs(local_trial.active_group, process_groups.active_group)
        self.assertIs(local_trial.stop_group, process_groups.stop_group)

    def test_permission_error_requires_observed_absence_before_success(self):
        child = Mock(pid=12345)
        child.wait.return_value = 0
        with (
            tempfile.TemporaryDirectory() as folder,
            patch("helpers.check_runner.subprocess.Popen", return_value=child),
            patch("helpers.process_groups.os.killpg", side_effect=PermissionError),
            patch(
                "helpers.process_groups.active_group", return_value=False
            ) as observed,
        ):
            result = run_check("fixture", ["fixture-command"], 1, Path(folder), {})
        self.assertTrue(result["passed"])
        self.assertEqual(result["exit_code"], 0)
        self.assertFalse(result["timed_out"])
        self.assertTrue(observed.called)

    def test_active_or_unknown_group_cleanup_cannot_pass_even_if_command_succeeded(
        self,
    ):
        for failure in [PermissionError(), RuntimeError("unknown liveness")]:
            child = Mock(pid=12345)
            child.wait.return_value = 0
            with (
                self.subTest(failure=type(failure).__name__),
                tempfile.TemporaryDirectory() as folder,
                patch("helpers.check_runner.subprocess.Popen", return_value=child),
                patch("helpers.process_groups.os.killpg", side_effect=PermissionError),
                patch("helpers.process_groups.active_group", side_effect=failure),
            ):
                result = run_check("fixture", ["fixture-command"], 1, Path(folder), {})
            self.assertFalse(result["passed"])
            self.assertEqual(result["exit_code"], 0)
            self.assertFalse(result["timed_out"])
            self.assertEqual(result["cleanup_failure"]["type"], type(failure).__name__)
            self.assertEqual(result["cleanup_failure"]["process_group"], child.pid)

    def test_command_failure_and_timeout_remain_failed_after_verified_cleanup(self):
        for outcome in [7, subprocess.TimeoutExpired(["fixture-command"], 1)]:
            child = Mock(pid=12345)
            child.wait.side_effect = [outcome]
            with (
                self.subTest(outcome=type(outcome).__name__),
                tempfile.TemporaryDirectory() as folder,
                patch("helpers.check_runner.subprocess.Popen", return_value=child),
                patch("helpers.process_groups.stop_group", return_value=False) as stop,
                patch("helpers.process_groups.active_group", return_value=False),
            ):
                result = run_check("fixture", ["fixture-command"], 1, Path(folder), {})
            self.assertFalse(result["passed"])
            self.assertEqual(
                result["timed_out"], isinstance(outcome, subprocess.TimeoutExpired)
            )
            self.assertEqual(result["exit_code"], 7 if outcome == 7 else None)
            self.assertNotIn("cleanup_failure", result)
            stop.assert_called_once_with(child, grace_seconds=5)

    def test_reaped_leader_does_not_hide_an_active_descendant_group(self):
        child = Mock(pid=12345)
        child.wait.return_value = 0
        with (
            tempfile.TemporaryDirectory() as folder,
            patch("helpers.check_runner.subprocess.Popen", return_value=child),
            patch("helpers.process_groups.stop_group", return_value=False),
            patch("helpers.process_groups.active_group", return_value=True),
        ):
            result = run_check("fixture", ["fixture-command"], 1, Path(folder), {})
        self.assertFalse(result["passed"])
        self.assertEqual(result["exit_code"], 0)
        self.assertEqual(result["cleanup_failure"]["type"], "RuntimeError")

    def test_unstartable_command_does_not_signal_any_group(self):
        with (
            tempfile.TemporaryDirectory() as folder,
            patch(
                "helpers.check_runner.subprocess.Popen", side_effect=FileNotFoundError
            ),
            patch("helpers.process_groups.stop_group") as stop,
        ):
            result = run_check("fixture", ["fixture-command"], 1, Path(folder), {})
        self.assertFalse(result["passed"])
        self.assertIsNone(result["exit_code"])
        stop.assert_not_called()


@unittest.skipUnless(os.name == "posix", "owned process groups require POSIX")
class ActualGroupTests(unittest.TestCase):
    def test_real_timeout_reaps_its_owned_process_group(self):
        with tempfile.TemporaryDirectory() as folder:
            result = run_check(
                "owned-timeout",
                [
                    sys.executable,
                    "-c",
                    "import os,time; print(os.getpid(),flush=True); time.sleep(30)",
                ],
                2,
                Path(folder),
                dict(os.environ),
            )
            pid = int((Path(folder) / "owned-timeout.log").read_text().splitlines()[0])
        self.assertTrue(result["timed_out"])
        self.assertFalse(result["passed"])
        self.assertIsNone(result["exit_code"])
        self.assertNotIn("cleanup_failure", result)
        self.assertFalse(process_groups.active_group(pid))


if __name__ == "__main__":
    unittest.main()
