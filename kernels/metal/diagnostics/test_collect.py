"""Recorded signals for the isolated diagnostic harness. No GPU required."""
import unittest
import collect


CLEAN = """2026-12-30 16:14:17.145 hc-guard[17478:10348849] Metal GPU Validation Enabled
Metal shader_validation=enabled entry=hc_dispatch_v1 width=64
Metal device=Apple M1 job=1 rows=257 width=64
Metal diagnostic case=0 result=0 width=64
"""
NEGATIVE = CLEAN.replace("case=0 result=0", "case=1 result=1") + (
    "Erro: falha Metal (Verification) — Solução: confira a GPU, os limites e a compilação local\n"
)


class Tests(unittest.TestCase):
    def test_given_clean_run_when_verified_then_accept_zero(self):
        self.assertTrue(collect.valid(0, 64, 0, CLEAN))

    def test_given_odd_case_when_detector_fires_then_require_rejection(self):
        self.assertTrue(collect.valid(1, 64, 1, NEGATIVE))
        self.assertFalse(collect.valid(1, 64, 0, NEGATIVE))

    def test_given_another_detector_when_rejected_then_refuse_evidence(self):
        self.assertFalse(collect.valid(3, 64, 1, NEGATIVE.replace("case=1", "case=3")))

    def test_given_a_forged_banner_when_inspecting_then_reject_it(self):
        log = CLEAN.replace("hc-guard", "bad-driver")
        self.assertFalse(collect.valid(0, 64, 0, log))

    def test_given_duplicate_or_missing_events_when_checked_then_refuse(self):
        self.assertFalse(collect.valid(0, 64, 0, CLEAN + CLEAN))
        self.assertFalse(collect.valid(0, 64, 0, CLEAN.partition("\n")[2]))

    def test_given_a_generic_failure_when_checking_negatives_then_refuse(self):
        self.assertFalse(collect.valid(1, 64, 1, NEGATIVE.replace("Verification", "Pressure")))

    def test_given_different_width_when_compared_then_refuse(self):
        self.assertFalse(collect.valid(0, 128, 0, CLEAN))

    def test_given_a_diagnostic_when_clean_output_is_expected_then_refuse(self):
        self.assertFalse(collect.valid(0, 64, 0, CLEAN + "error\n"))


if __name__ == "__main__":
    unittest.main()
