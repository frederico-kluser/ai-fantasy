"""Offline checks of the Rust to AIR bridge and its artifact boundary."""

import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

import bridge
import build

HERE = Path(__file__).resolve().parent


def compile_in(output):
    return subprocess.run(
        [sys.executable, HERE / "build.py", output],
        text=True, capture_output=True, check=False,
    )


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


class IntegrityTests(unittest.TestCase):
    def test_given_a_modified_source_when_checked_then_it_is_rejected(self):
        actual = (HERE / "draws.rs").read_bytes() + b" "
        expected = bridge.SOURCES["kernels/metal/draws.rs"]
        with self.assertRaisesRegex(ValueError, "draws.rs"):
            bridge.verified(actual, expected, "draws.rs")

    def test_given_unknown_llvm_when_lowering_then_the_entry_is_rejected(self):
        llvm = "define void @bad() {\nstart:\n  call void @foreign()\n}\n"
        with self.assertRaisesRegex(ValueError, "AIR"):
            bridge.lower(llvm, "bad", "")

    def test_given_a_changed_metadata_target_when_checked_then_it_is_rejected(self):
        actual = (HERE / "abi.ll.in").read_bytes().replace(b"air64", b"arm64")
        with self.assertRaisesRegex(ValueError, "abi.ll.in"):
            bridge.verified(actual, bridge.SOURCES["kernels/metal/abi.ll.in"], "abi.ll.in")

    @patch("build.run", side_effect=[build.RUST_VERSION, "wrong version"])
    def test_given_other_metal_when_checking_tools_then_compilation_stops(self, run):
        with self.assertRaisesRegex(ValueError, "Metal"):
            build.check_tools(HERE)

    def test_given_a_foreign_binary_when_checking_the_library_then_it_is_rejected(self):
        with self.assertRaisesRegex(ValueError, "draws.metallib"):
            build.library_digest("draws", b"unknown")


class BuildTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)

    def test_given_an_existing_library_when_building_then_it_is_preserved(self):
        library = self.root / "dispatch.metallib"
        library.write_bytes(b"old")
        result = compile_in(self.root)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Erro:", result.stderr)
        self.assertEqual(library.read_bytes(), b"old")
        self.assertFalse((self.root / "manifest.json").exists())

    def test_given_matching_tools_when_building_then_outputs_are_reproducible(self):
        first = self.root / "a"
        second = self.root / "b"
        one = compile_in(first)
        self.assertEqual(one.returncode, 0, one.stderr)
        two = compile_in(second)
        self.assertEqual(two.returncode, 0, two.stderr)
        record = json.loads((first / "manifest.json").read_text())
        self.assertEqual(record, json.loads((second / "manifest.json").read_text()))
        self.assertEqual(set(record["kernels"]), {"dispatch", "memory", "draws"})
        self.check_library(record, first, second, "dispatch")
        self.check_library(record, first, second, "memory")
        self.check_library(record, first, second, "draws")

    def check_library(self, record, first, second, name):
        metadata = record["kernels"][name]
        self.assertEqual(metadata["entry"], f"hc_{name}_v1")
        self.assertEqual(metadata["library"], digest(first / (name + ".metallib")))
        self.assertEqual(metadata["library"], digest(second / (name + ".metallib")))


if __name__ == "__main__":
    unittest.main()
