"""T1. Follow the actual worker and retain the dedicated tool controls.
T2. Wait only before starting a process. Never grant after a failed health check.
T3. Reject diverging binaries or duplicate output before touching the GPU.
"""
from pathlib import Path
import unittest
from unittest.mock import patch

import diagnose_clock_cuda as run


class Launch(unittest.TestCase):
    def test_given_a_worker_when_checked_then_follow_the_real_child(self):
        options = run.flags("memcheck")
        self.assertIn(("--target-processes", "all"), list(zip(options, options[1:])))
        self.assertIn(("--target-processes-filter", "hc-guard"), list(zip(options, options[1:])))
        self.assertIn(("--leak-check", "full"), list(zip(options, options[1:])))
        self.assertIn(("--padding", "16"), list(zip(options, options[1:])))

    def test_given_races_when_limiting_analysis_threads_then_keep_all_reports(self):
        options = run.flags("racecheck")
        self.assertIn(("--racecheck-report", "all"), list(zip(options, options[1:])))
        self.assertIn(("--racecheck-num-workers", "1"), list(zip(options, options[1:])))

    def test_given_an_unknown_tool_when_selecting_then_fail_closed(self):
        with self.assertRaises(ValueError):
            run.flags("invalid")

    def test_given_a_slow_preparation_when_pacing_then_delay_the_next_process(self):
        self.assertGreater(run.pause(2_540_000), run.pause(1_500_000))

    @patch("diagnose_clock_cuda.sensors", return_value=(10240, 0))
    def test_given_low_memory_when_waiting_then_refuse_immediately(self, _):
        with self.assertRaisesRegex(ValueError, "margem"):
            run.ready()

    def test_given_the_wrong_worker_when_comparing_binaries_then_stop(self):
        with self.assertRaisesRegex(ValueError, "executáveis"):
            run.identities(b"worker other\nconsumer wrong\n", Path(__file__), Path(__file__))


if __name__ == "__main__":
    unittest.main()
