"""Check the Mac launcher offline, including argument boundaries."""

import os
from pathlib import Path
import subprocess
import tempfile
import unittest

CHECK = Path(__file__).with_name("check.sh").resolve()


class PilotCommand(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        root = Path(temp.name)
        self.out = root / "output folder"
        self.env = dict(os.environ, PATH=f"{root}:/usr/bin:/bin",
                        CARGO_TARGET_DIR=str(self.out), TMPDIR=str(root))
        self.tool(root / "uname", 'case "$1" in -s) echo Darwin;; -m) echo arm64;; esac')
        self.tool(root / "rustup", 'echo "$TMPDIR/rustc"')
        self.tool(root / "rustc", 'echo "$TMPDIR"')
        self.tool(root / "cargo", 'echo "$@"')
        binary = self.out / "release/examples/check_local_village"
        binary.parent.mkdir(parents=True)
        self.tool(binary, 'test -d "$(dirname "$2")" && test ! -e "$2" && echo "worker=$1"')

    def tool(self, file, command):
        file.write_text("#!/bin/bash\n" + command + "\n")
        file.chmod(0o700)

    def invoke(self, *flags):
        return subprocess.run(["/bin/bash", CHECK, *flags], env=self.env,
                              text=True, capture_output=True, timeout=10)

    def test_given_village_when_launching_then_use_the_matching_frozen_worker(self):
        result = self.invoke("--village")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout.count("--frozen"), 2)
        self.assertIn("--bin hc-guard", result.stdout)
        self.assertIn("--example check_local_village", result.stdout)
        self.assertIn(f"worker={self.out}/release/hc-guard", result.stdout)

    def test_given_extra_arguments_when_launching_then_reject_before_compiling(self):
        result = self.invoke("--village", "other")
        self.assertEqual(result.returncode, 2)
        self.assertEqual(result.stdout, "")


if __name__ == "__main__":
    unittest.main()
