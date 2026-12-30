"""Synthetic traces test the receipt reader, separately from physical dispatches."""
import unittest
import trace_hcvm
from collect import REJECTION

BANNER = ("2026-12-30 16:14:17.145 hc-guard[17478:10348849] Metal GPU Validation Enabled\n"
          "Metal shader_validation=enabled entry=hc_memory_v1 width=64\n")
INDEX = "Metal stores op=1 rows=33 width=64 marks=33\n"
STEP = "Metal stores op=2 rows=33 width=64 marks=132\n"
DONE = "Metal released=1 launches=2 after=393216\nMetal device=Apple M1 job=8 rows=33 width=64\n"


def telemetry(grants, buffers, phases):
    lines = ["Metal context=1 baseline=393216 recommended=10 max=5 pipeline=1 queue=393216"]
    lines.extend(f"Metal supervisor grant={grant} rss=10 available=20 elapsed_us=1" for grant in grants)
    lines.extend(f"Metal buffer={buffer} requested=1 allocated=1 reserved=2" for buffer in buffers)
    lines.extend(f"Metal phase={phase} price=2 live=1 delta=1 current=393217 host_price=1 staging=0"
                 for phase in phases)
    return "\n".join(lines) + "\n"


GRANTS = [1, 2, 3, 90, 4, 6, 91, 7, 8, 10, 92, 93, 94, 5]
BUFFERS = ["root", "published", "index", "next", "scratch"]
PHASES = ["upload", "index", "step", "publish", "download"]
GOOD = BANNER + telemetry(GRANTS, BUFFERS, PHASES) + INDEX + STEP + DONE


class Tests(unittest.TestCase):
    def test_given_a_verified_duplicate_when_rejected_then_accept_only_the_full_trace(self):
        lines = BANNER + telemetry(GRANTS[:6] + [5], BUFFERS[:3], PHASES[:1])
        lines += "Metal stores rejected op=1 rows=257 width=64 duplicate=257\n"
        lines += REJECTION + "\n" + REJECTION.replace("Verification", "Dispatch") + "\n"
        self.assertTrue(trace_hcvm.duplicate(64, lines))
        self.assertFalse(trace_hcvm.duplicate(64, lines.replace("grant=5", "grant=91")))
        self.assertFalse(trace_hcvm.duplicate(64, lines.replace("Dispatch", "Pressure")))
        self.assertFalse(trace_hcvm.duplicate(64, lines.replace(" duplicate=257", "")))
        self.assertFalse(trace_hcvm.duplicate(64, lines.replace("duplicate=257", "duplicate=1")))
        self.assertFalse(trace_hcvm.duplicate(64, lines.removeprefix(BANNER)))
        self.assertFalse(trace_hcvm.duplicate(64, lines + "other fault\n"))

    def test_given_two_complete_launches_when_read_then_accept_ordered_totals(self):
        self.assertTrue(trace_hcvm.valid(33, 64, False, GOOD))

    def test_given_missing_reordered_or_duplicate_mark_when_counting_then_reject(self):
        self.assertFalse(trace_hcvm.valid(33, 64, False, GOOD.replace("marks=132", "marks=131")))
        self.assertFalse(trace_hcvm.valid(33, 64, False, BANNER + STEP + INDEX + DONE))
        self.assertFalse(trace_hcvm.valid(33, 64, False, GOOD + STEP))

    def test_given_missing_measurements_or_leak_when_complete_then_reject(self):
        self.assertFalse(trace_hcvm.valid(33, 64, False, BANNER + INDEX + STEP + DONE))
        self.assertFalse(trace_hcvm.valid(33, 64, False, GOOD.replace("after=393216", "after=393217")))
        self.assertFalse(trace_hcvm.valid(33, 64, False, GOOD.replace("phase=step", "phase=publish")))
        self.assertFalse(trace_hcvm.valid(33, 64, False, GOOD.replace("grant=94", "grant=95")))
        self.assertFalse(trace_hcvm.valid(33, 64, False, GOOD.replace("buffer=root", "buffer=index")))

    def test_given_an_error_when_launches_also_appear_then_refuse(self):
        self.assertFalse(trace_hcvm.valid(33, 64, False, GOOD + "erro\n"))

    def test_given_an_unverified_pipeline_when_checking_then_require_activation(self):
        self.assertFalse(trace_hcvm.valid(33, 64, False, GOOD.removeprefix(BANNER)))


if __name__ == "__main__":
    unittest.main()
