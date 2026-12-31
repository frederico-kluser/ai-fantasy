"""Host-only tests for the closed HCVM evidence format."""
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory
import trace_bounds as lab
from collect import REPO
from hcvm_build import prepare
from hcvm_fixture import GRANT, LOG


class Plan(unittest.TestCase):
    def test_given_both_modes_when_enumerating_then_cover_each_boundary(self):
        matrix = list(lab.cases())
        self.assertEqual((len(matrix), len(set(matrix))), (66, 66))
        self.assertIn((381300, 64, False, 0), matrix)
        self.assertIn((190649, 256, True, 0), matrix)
        self.assertIn((190650, 128, True, 0), matrix)
        self.assertIn((0, 128, False, 0), matrix)
        self.assertIn((257, 128, False, 6), matrix)

    def test_given_maxima_when_reserving_then_fit_every_phase(self):
        self.assertEqual(lab.sizes(381300, False), [1525340, 4194352, 1525216, 4194352, 3050416])
        self.assertEqual(lab.sizes(190649, True), [762736, 2097200, 762612, 2097200, 1525208, 2097200])

    def test_given_preflight_refusal_when_summarizing_then_require_exact_reason(self):
        case = (0, 64, False, 0)
        message = lab.REJECTION.replace("Verification", "Input") + "\n"
        self.assertTrue(lab.valid(case, 1, message))
        self.assertFalse(lab.valid(case, 0, message))
        self.assertFalse(lab.valid(case, 1, message + "Metal buffer=root\n"))

    def test_given_isolation_when_patching_then_keep_admission_and_production_untouched(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            prepare(root)
            probe = "crates/driver/src/device/probe/memory.rs"
            self.assertEqual((root / probe).read_bytes(), (REPO / probe).read_bytes())
            self.assertIn("fn observe(self, column:", (root / "kernels/memory/mod.rs").read_text())
            self.assertNotIn("fn observe(self, column:", (REPO / "kernels/memory/mod.rs").read_text())


class Corpus(unittest.TestCase):
    case = (1, 64, False, 0)

    def test_given_complete_report_when_verified_then_records_balance(self):
        self.assertTrue(lab.valid(self.case, 0, LOG))

    def test_given_unexpected_counts_when_verifying_then_reject(self):
        self.assertFalse(lab.valid(self.case, 0, LOG.replace("owners=1", "owners=2")))
        self.assertFalse(lab.valid(self.case, 0, LOG.replace("reads=5", "reads=4")))
        self.assertFalse(lab.valid(self.case, 0, LOG.replace("guards=18", "guards=16")))
        self.assertFalse(lab.valid(self.case, 0, LOG.replace("live=332", "live=331")))
        self.assertFalse(lab.valid(self.case, 0, LOG.replace("after=24543232", "after=24543233")))

    def test_given_incomplete_or_reordered_telemetry_when_verifying_then_reject(self):
        self.assertFalse(lab.valid(self.case, 0, LOG.replace(GRANT.format(94) + "\n", "")))
        self.assertFalse(lab.valid(self.case, 0, LOG + LOG))
        grant = GRANT.format(5) + "\n"
        self.assertFalse(lab.valid(self.case, 0, LOG.replace(grant, "") + grant))

    def test_given_stale_sensor_or_invalid_margin_when_verifying_then_reject(self):
        self.assertFalse(lab.valid(self.case, 0, LOG.replace("11500000000", "10737418240")))
        self.assertFalse(lab.valid(self.case, 0, LOG.replace("elapsed_us=123", "elapsed_us=10000000")))
        self.assertFalse(lab.valid(self.case, 0, LOG.replace("recommended=12884901888", "recommended=1")))


if __name__ == "__main__":
    unittest.main()
