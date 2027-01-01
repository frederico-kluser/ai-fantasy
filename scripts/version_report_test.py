"""Contract tests for the release report. No GPU, clock or external service."""
from pathlib import Path
import os
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import version_report as vr


class Versions(unittest.TestCase):
    def test_given_two_suites_when_counted_then_include_both(self):
        row = "test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.4s\n"
        self.assertEqual(vr.passed(row*2), 4)

    def test_given_filtered_tests_when_summarized_then_refuse(self):
        row = "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.4s\n"
        self.assertRaises(ValueError, vr.passed, row)

    def test_given_no_tests_when_summarized_then_refuse(self):
        self.assertRaises(ValueError, vr.passed, "")

    def test_given_protected_branch_when_recording_then_refuse(self):
        self.assertRaises(ValueError, vr.branch, "main")
        self.assertRaises(ValueError, vr.branch, "release/next")
        self.assertRaises(ValueError, vr.branch, "")


    def test_given_failure_when_leaving_then_record_exit_and_clean_only_owned_target(self):
        error = subprocess.CalledProcessError(101, ["cargo", "test", "private-value"])
        with tempfile.TemporaryDirectory() as name, patch.object(vr, "ROOT", Path(name)):
            with patch.object(vr, "measure", side_effect=error), patch.object(vr, "dispose") as cleanup:
                self.assertRaises(subprocess.CalledProcessError, vr.execute, "b"*40, "my-target")
            cleanup.assert_called_once_with("my-target")
            report, = Path(name).rglob("*.md")
            self.assertIn("101", report.read_text())
            self.assertNotIn("private-value", report.read_text())

class History(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.git("init", "-q", "-b", "build/measure")
        self.git("config", "user.name", "Test")
        self.git("config", "user.email", "test@example.invalid")
        self.put("rust-toolchain.toml", '[toolchain]\nchannel="1.100.1"')
        self.put("Cargo.toml", '[workspace.package]\nversion="0.0.0"')
        self.put("package.json", '{"version":"0.0.0"}')
        self.put(".release-please-manifest.json", '{".":"0.0.0"}')
        self.base = self.commit()
        self.put(".release-please-manifest.json", '{".":"0.1.0"}')
        self.revision = self.commit()

    def git(self, *args):
        env = dict(os.environ, GIT_CONFIG_NOSYSTEM="1", GIT_CONFIG_GLOBAL=os.devnull)
        return subprocess.check_output(["git", *args], env=env, cwd=self.root, text=True).strip()

    def put(self, name, value):
        path = self.root/name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(value)

    def commit(self):
        self.git("add", ".")
        self.git("commit", "-qm", "test(release): record version")
        return self.git("rev-parse", "HEAD")

    def record(self):
        name, data = vr.render(self.root, self.revision, 42, 123)
        self.put(name, data)
        return self.commit()

    def test_given_version_change_when_report_absent_then_fail(self):
        self.assertRaises(ValueError, vr.check, self.root, self.base, self.revision, 42)

    def test_given_report_when_unchanged_then_accept(self):
        self.assertTrue(vr.check(self.root, self.base, self.record(), 42))

    def test_given_other_test_count_when_compared_then_fail(self):
        self.assertRaises(ValueError, vr.check, self.root, self.base, self.record(), 41)

    def test_given_new_code_when_reusing_the_report_then_fail(self):
        self.record()
        self.put("engine.rs", "fn new_code() {}")
        self.assertRaises(ValueError, vr.check, self.root, self.base, self.commit(), 42)

    def test_given_second_candidate_when_retested_then_accept_latest_result(self):
        self.record()
        self.put("engine.rs", "fn v2() {}")
        self.revision = self.commit()
        self.assertTrue(vr.check(self.root, self.base, self.record(), 42))

    def test_given_unchanged_versions_when_checking_then_no_report_required(self):
        self.put("engine.rs", "fn demo() {}")
        self.assertFalse(vr.check(self.root, self.revision, self.commit(), 42))


if __name__ == "__main__":
    unittest.main()
