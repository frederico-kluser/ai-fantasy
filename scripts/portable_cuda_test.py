"""Test the schedule and trace verifier without loading a driver."""
from collections import Counter
import unittest

import portable_cuda as cuda


class Dispatch(unittest.TestCase):
    def test_given_two_routes_when_planned_then_all_clocks_are_present(self):
        self.assertEqual([len(cuda.plan(i)) for i in (False, True)], [114, 129])
        self.assertEqual(Counter(m for m, _ in cuda.plan(True)), {
            "clock": 48, "geography": 11, "resident": 37, "planning": 24,
            "trade": 4, "production": 1, "encounter": 4,
        })

    def test_given_import_when_replaying_then_clocks_precede_residents(self):
        self.assertEqual(cuda.plan(True)[:17], [("clock", 1)]*15 +
                         [("geography", 1), ("resident", 100)])

    def test_given_incomplete_trace_when_checked_then_rejected(self):
        with self.assertRaises(ValueError):
            cuda.telemetry("", False, 64, {}, ())

    def test_given_late_command_when_checked_then_rejected(self):
        with self.assertRaises(ValueError):
            cuda.check("a entry=hc_history_v1 grid=2 block=64 rows=100 bytes=204800 "
                       "gpu_ns=10 wall_us=100001 live=0", 100, 64, "a", {})

    def test_given_wrong_module_when_checked_then_rejected(self):
        with self.assertRaises(ValueError):
            cuda.check("b entry=hc_history_v1 grid=2 block=64 rows=100 bytes=204800 "
                       "gpu_ns=10 wall_us=30 live=0", 100, 64, "a", {})


if __name__ == "__main__":
    unittest.main()
