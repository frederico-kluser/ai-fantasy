"""Audit uninstrumented HCVM telemetry against archived M1 traces."""
import re
import unittest

from collect import REPO
from host_sessions import memory

ARCHIVE = (REPO / "docs/evaluation/2026-12-30-vrm-01-gpu.txt").read_text()


def sample(case):
    body = ARCHIVE.split(f"--- {case}.log ---\n", 1)[1]
    return body.split("\n\n", 1)[0].splitlines()


GOOD = sample("ok-true-33-128")


def valid(lines):
    return memory(lines, 0, 33, 128, True)


def changed(original, mutation):
    return "\n".join(GOOD).replace(original, mutation, 1).splitlines()


class Sessions(unittest.TestCase):
    def test_given_real_m1_runs_when_replaying_then_accept_all_sizes_and_widths(self):
        names = re.findall(r"^--- (ok-(true|false)-(\d+)-(\d+))\.log ---$", ARCHIVE, re.MULTILINE)
        self.assertEqual(len(names), 42)
        for name, flag, rows, width in names:
            with self.subTest(name=name):
                self.assertTrue(memory(sample(name), 0, int(rows), int(width), flag == "true"))

    def test_given_boundary_refusals_when_replaying_then_require_the_matching_limit(self):
        self.assertTrue(memory(sample("refused-false-0"), 1, 0, 128, False))
        self.assertTrue(memory(sample("refused-true-0"), 1, 0, 256, True))
        self.assertTrue(memory(sample("refused-false-381301"), 1, 381301, 64, False))
        self.assertTrue(memory(sample("refused-true-190650"), 1, 190650, 256, True))
        self.assertFalse(memory(sample("refused-true-190650"), 1, 381301, 64, False))
        self.assertFalse(memory(sample("refused-true-0"), 1, 190650, 256, True))

    def test_given_an_invalid_status_or_a_grant_before_refusal_then_reject(self):
        self.assertFalse(memory(GOOD, 1, 33, 128, True))
        self.assertFalse(memory(sample("refused-true-0"), 0, 0, 64, True))
        self.assertFalse(memory(GOOD[:1] + sample("refused-true-0"), 1, 0, 64, True))

    def test_given_a_different_job_or_geometry_when_verifying_then_reject(self):
        self.assertFalse(memory(GOOD, 0, 32, 128, True))
        self.assertFalse(memory(GOOD, 0, 33, 64, True))
        self.assertFalse(memory(GOOD, 0, 33, 128, False))
        self.assertFalse(valid(changed("job=9", "job=8")))

    def test_given_any_missing_or_repeated_line_when_verifying_then_reject(self):
        for i, line in enumerate(GOOD):
            with self.subTest(line=line):
                self.assertFalse(valid(GOOD[:i] + GOOD[i + 1:]))
                self.assertFalse(valid(GOOD[:i] + [line] + GOOD[i:]))

    def test_given_an_early_device_or_an_unrelated_diagnostic_then_reject(self):
        self.assertFalse(valid(GOOD[:-2] + GOOD[-2:][::-1]))
        self.assertFalse(valid(GOOD + ["Metal shader_validation=enabled entry=hc_memory_v1 width=128"]))
        self.assertFalse(valid([]))

    def test_given_inconsistent_allocation_or_release_when_verifying_then_reject(self):
        self.assertFalse(valid(changed("reserved=2097152", "reserved=4194304")))
        self.assertFalse(valid(changed("allocated=112", "allocated=111")))
        self.assertFalse(valid(changed("host_price=98304", "host_price=65536")))
        self.assertFalse(valid(changed("delta=0", "delta=1")))
        self.assertFalse(valid(changed("after=393216", "after=393217")))

    def test_given_invalid_supervision_when_verifying_then_reject(self):
        self.assertFalse(valid(changed("rss=", "rss=99999999999")))
        self.assertFalse(valid(changed("available=", "available=-")))
        self.assertFalse(valid(changed("elapsed_us=", "elapsed_us=10000000")))
        self.assertFalse(valid(changed("recommended=12884901888", "recommended=1")))
        self.assertFalse(valid(changed("grant=9 ", "grant=8 ")))


if __name__ == "__main__":
    unittest.main()
