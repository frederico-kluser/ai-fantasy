"""T1. Isolate each Cargo run and list without touching the target.
T2. Reject path substitution, edits, evidence, active users and locks.
T3. Preserve the child status and clean only the verified target with Cargo.
"""
import fcntl
import io
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import clean_builds as builds


class Targets(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        stream = redirect_stdout(io.StringIO())
        stream.__enter__()
        self.addCleanup(stream.__exit__, None, None, None)
        self.base = Path(temp.name).resolve()
        self.target = builds.allocate(self.base)
        cargo = patch.object(builds, "cargo", return_value=0)
        monitor = patch.object(builds, "idle")
        self.cargo = cargo.start()
        self.monitor = monitor.start()
        self.addCleanup(cargo.stop)
        self.addCleanup(monitor.stop)

    def run_build(self, code=0):
        def generate(args, path):
            self.assertEqual(path, self.target)
            group = path / "debug"
            group.mkdir(exist_ok=True)
            (group / ".cargo-build-lock").touch()
            (group / "hc-guard").write_bytes(b"fixture")
            return code
        self.cargo.side_effect = generate
        status = builds.run(self.target, ["cargo", "test", "--workspace", "--frozen"])
        self.cargo.reset_mock(side_effect=True)
        return status

    def refused(self, path):
        with self.assertRaises((ValueError, OSError)):
            builds.inspect(path, apply=True)
        self.cargo.assert_not_called()

    def test_given_a_build_when_listing_then_keep_all_outputs(self):
        self.run_build()
        stream = io.StringIO()
        with redirect_stdout(stream):
            self.assertEqual(builds.main([str(self.target)]), 0)
        self.assertIn(str(self.target), stream.getvalue())
        self.assertTrue((self.target / "debug/hc-guard").exists())
        self.cargo.assert_not_called()

    def test_given_a_failure_when_recorded_then_retain_exit_code_and_outside_log(self):
        log = self.base / "failure.log"
        log.write_text("failure")
        self.assertEqual(self.run_build(101), 101)
        builds.inspect(self.target, apply=False)
        self.assertEqual(log.read_text(), "failure")
        self.cargo.assert_not_called()

    def test_given_an_edited_binary_when_cleaning_then_refuse(self):
        self.run_build()
        (self.target / "debug/hc-guard").write_bytes(b"changed")
        self.refused(self.target)

    def test_given_a_user_file_when_running_again_then_never_adopt_it(self):
        (self.target / "notes.md").write_text("draft")
        with self.assertRaises(ValueError):
            builds.run(self.target, ["cargo", "xtask", "graph"])
        self.cargo.assert_not_called()

    def test_given_a_symlink_to_data_when_applying_then_refuse(self):
        (self.target / "debug").symlink_to(self.base, target_is_directory=True)
        self.refused(self.target)

    def test_given_an_alias_to_the_target_when_applying_then_refuse(self):
        alias = self.base / "alias"
        alias.symlink_to(self.target.parent, target_is_directory=True)
        self.refused(alias / "target")

    def test_given_a_repository_when_applying_then_refuse(self):
        self.refused(builds.ROOT)

    def test_given_a_legacy_target_when_it_has_only_a_tag_then_refuse(self):
        legacy = self.base / "target"
        legacy.mkdir()
        (legacy / "CACHEDIR.TAG").write_bytes(builds.TAG)
        self.refused(legacy)

    def test_given_a_missing_tag_when_applying_then_refuse(self):
        (self.target / "CACHEDIR.TAG").unlink()
        self.refused(self.target)

    def test_given_a_locked_build_when_applying_then_refuse(self):
        self.run_build()
        with (self.target / "debug/.cargo-build-lock").open("rb") as lock:
            fcntl.flock(lock, fcntl.LOCK_EX)
            self.refused(self.target)

    def test_given_a_running_monitor_when_applying_then_refuse(self):
        self.monitor.side_effect = ValueError("ocupado")
        self.refused(self.target)

    def test_given_an_unexpected_cargo_remainder_when_cleaning_then_do_not_remove_it(self):
        self.run_build()
        with self.assertRaises(ValueError):
            builds.inspect(self.target, apply=True)
        self.cargo.assert_called_once_with(
            ["cargo", "clean", "--frozen", "--target-dir", str(self.target)], self.target)
        self.assertTrue((self.target / "debug/hc-guard").exists())

    def test_given_a_clean_target_when_cargo_succeeds_then_only_release_our_envelope(self):
        def clean(args, path):
            self.assertEqual(path, self.target)
            (path / "CACHEDIR.TAG").unlink()
            path.rmdir()
            return 0
        self.cargo.side_effect = clean
        sibling = self.base / "kept"
        sibling.touch()
        builds.inspect(self.target, apply=True)
        self.assertEqual(list(self.base.iterdir()), [sibling])

    def test_given_an_unrelated_repository_when_allocating_then_refuse(self):
        (self.base / ".git").mkdir()
        with self.assertRaises(ValueError):
            builds.allocate(self.base)


    def test_given_a_replaced_root_when_all_names_match_then_refuse(self):
        self.target.rename(self.base / "prior")
        self.target.mkdir(mode=0o700)
        (self.target / "CACHEDIR.TAG").write_bytes(builds.TAG)
        self.refused(self.target)

    def test_given_a_live_lease_when_running_again_then_do_not_start(self):
        with builds.lease(self.target):
            with self.assertRaises(BlockingIOError):
                builds.run(self.target, ["cargo", "xtask", "graph"])
        self.cargo.assert_not_called()

    def test_given_a_file_added_during_process_inspection_when_applying_then_refuse(self):
        self.run_build()
        self.monitor.side_effect = lambda path: (path / "debug/other").touch()
        self.refused(self.target)

    def test_given_a_failed_test_with_an_embedded_log_then_preserve_both_log_and_status(self):
        def generate(args, path):
            (path / "debug").mkdir()
            (path / "debug/failure.log").write_bytes(b"evidence")
            return 101
        self.cargo.side_effect = generate
        with redirect_stderr(io.StringIO()) as errors:
            self.assertEqual(builds.run(self.target, ["cargo", "test", "--frozen"]), 101)
        self.assertIn("preserve a pasta", errors.getvalue())
        self.cargo.reset_mock()
        self.refused(self.target)
        self.assertEqual((self.target / "debug/failure.log").read_bytes(), b"evidence")

    def test_given_a_cleanup_command_when_forwarded_then_reject(self):
        with self.assertRaises(ValueError):
            builds.main(["--run", str(self.target), "cargo", "clean"])
        self.cargo.assert_not_called()

    def test_given_a_target_override_when_forwarded_then_reject(self):
        with self.assertRaises(ValueError):
            builds.main(["--run", str(self.target), "cargo", "test", "--target-dir=other"])
        self.cargo.assert_not_called()

    def test_given_a_release_when_running_then_preserve_cargo_arguments(self):
        self.assertEqual(builds.main(["--run", str(self.target), "cargo", "xtask",
                                      "roadmap", "audit"]), 0)
        self.cargo.assert_called_once_with(["cargo", "xtask", "roadmap", "audit"], self.target)


class Controls(unittest.TestCase):
    @patch("clean_builds.sys.platform", "linux")
    def test_given_a_bind_mount_with_escaped_spaces_when_checking_then_refuse(self):
        row = b"101 100 8:3 / /tmp/fixture\\040name/debug rw - ext4 /dev/fake rw\n"
        with patch("builtins.open", return_value=io.BytesIO(row)):
            with self.assertRaises(ValueError):
                builds.unmounted(Path("/tmp/fixture name"))

    @patch("clean_builds.subprocess.run")
    def test_given_a_build_when_command_starts_then_override_both_cargo_directories(self, invoke):
        target = Path("/example/target")
        invoke.return_value.returncode = 101
        with patch.dict(os.environ, {"CARGO_TARGET_DIR": "/external", "CARGO_INCREMENTAL": "1"}):
            self.assertEqual(builds.cargo(["cargo", "test"], target), 101)
        env = invoke.call_args.kwargs["env"]
        self.assertEqual(env["CARGO_TARGET_DIR"], str(target))
        self.assertEqual(env["CARGO_BUILD_BUILD_DIR"], str(target))
        self.assertEqual(env["CARGO_BUILD_TARGET_DIR"], str(target))
        self.assertEqual(env["CARGO_INCREMENTAL"], "0")

    @patch("clean_builds.subprocess.run")
    def test_given_an_open_file_when_checking_processes_then_stop(self, invoke):
        invoke.return_value = subprocess.CompletedProcess([], 0, b"123", b"")
        with self.assertRaises(ValueError):
            builds.idle(Path("/fixture"))

    @patch("clean_builds.subprocess.run")
    def test_given_uncertain_monitoring_when_checking_processes_then_stop(self, invoke):
        invoke.return_value = subprocess.CompletedProcess([], 1, b"", b"warning")
        with self.assertRaises(ValueError):
            builds.idle(Path("/fixture"))

    @patch("clean_builds.subprocess.run")
    def test_given_no_open_files_when_checking_processes_then_allow(self, invoke):
        invoke.return_value = subprocess.CompletedProcess([], 1, b"", b"")
        builds.idle(Path("/fixture"))
        invoke.assert_called_once_with(["lsof", "-nP", "-t", "+D", "/fixture"],
                                       capture_output=True, timeout=60)

    @patch("clean_builds.subprocess.check_output", return_value=b".work/tracked")
    @patch("clean_builds.subprocess.run")
    def test_given_an_ignored_but_tracked_path_when_inspecting_then_refuse(self, check, names):
        with self.assertRaises(ValueError):
            builds.git_guard(builds.WORK / "fixture")
        check.assert_called_once()
        names.assert_called_once()

    @patch("clean_builds.subprocess.check_output", side_effect=[b"", b".work/staged-delete"])
    @patch("clean_builds.subprocess.run")
    def test_given_a_staged_deletion_when_inspecting_then_keep_head_data(self, _check, names):
        with self.assertRaises(ValueError):
            builds.git_guard(builds.WORK / "fixture")
        self.assertEqual(names.call_count, 2)


if __name__ == "__main__":
    unittest.main()
