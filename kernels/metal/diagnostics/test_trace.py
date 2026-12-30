"""Synthetic traces test the receipt reader, separately from physical dispatches."""
import unittest
import trace_hcvm
from collect import REJECTION

BANNER = ("2026-12-30 16:14:17.145 hc-guard[17478:10348849] Metal GPU Validation Enabled\n"
          "Metal shader_validation=enabled entry=hc_memory_v1 width=64\n")
INDEX = "Metal stores op=1 rows=33 width=64 marks=33\n"
STEP = "Metal stores op=2 rows=33 width=64 marks=132\n"
DONE = "Metal released=1 launches=2 after=393216\nMetal device=Apple M1 job=8 rows=33 width=64\n"
GOOD = BANNER + INDEX + STEP + DONE


class Tests(unittest.TestCase):
    def test_given_a_verified_duplicate_when_rejected_then_accept_only_the_full_trace(self):
        lines = BANNER + "Metal stores rejected op=1 rows=257 width=64\n"
        lines += REJECTION + "\n" + REJECTION.replace("Verification", "Dispatch") + "\n"
        self.assertTrue(trace_hcvm.duplicate(64, lines))
        self.assertFalse(trace_hcvm.duplicate(64, lines.removeprefix(BANNER)))
        self.assertFalse(trace_hcvm.duplicate(64, lines + "other fault\n"))

    def test_given_two_complete_launches_when_read_then_accept_ordered_totals(self):
        self.assertTrue(trace_hcvm.valid(33, 64, False, GOOD))

    def test_given_missing_reordered_or_duplicate_mark_when_counting_then_reject(self):
        self.assertFalse(trace_hcvm.valid(33, 64, False, GOOD.replace("marks=132", "marks=131")))
        self.assertFalse(trace_hcvm.valid(33, 64, False, BANNER + STEP + INDEX + DONE))
        self.assertFalse(trace_hcvm.valid(33, 64, False, GOOD + STEP))

    def test_given_an_error_when_launches_also_appear_then_refuse(self):
        self.assertFalse(trace_hcvm.valid(33, 64, False, GOOD + "erro\n"))

    def test_given_an_unverified_pipeline_when_checking_then_require_activation(self):
        self.assertFalse(trace_hcvm.valid(33, 64, False, GOOD.removeprefix(BANNER)))


if __name__ == "__main__":
    unittest.main()
