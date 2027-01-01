"""Offline invariants for the two physical transfers."""
import tempfile
import unittest
from pathlib import Path

import portable_results as results


TIMES = ("phase,ns\nvillage15,1\nwalk_pause,1\nwalk_close,1\nvillage30,2\n"
         "total15,1\ntotal30,3\ntotal,1000000000\n")
QUERIES = "day,mode,reader,lookup_ns,elapsed_ns\n" + "".join(
    f"{day},{mode},{reader},3,8\n" for day, mode in results.metal.GROUPS for reader in range(100))


class Results(unittest.TestCase):
    def test_given_one_hundred_queries_when_reported_then_rank_95(self):
        stats = results.metal.series(list(range(100, 0, -1)))
        self.assertEqual([stats["p50"], stats["p95"], stats["maximum"]], [50, 95, 100])

    def test_given_missing_queries_when_reviewed_then_rejected(self):
        with self.assertRaises(ValueError):
            results.metal.timings(TIMES, QUERIES[:-12])

    def test_given_changed_pending_action_when_compared_then_rejected(self):
        with tempfile.TemporaryDirectory() as name:
            first, second = Path(name)/"a", Path(name)/"b"
            first.mkdir()
            second.mkdir()
            for item in results.FILES:
                (first/item).write_bytes(b"a")
                (second/item).write_bytes(b"b" if item == "walk.hcw" else b"a")
            with self.assertRaisesRegex(ValueError, "walk.hcw"):
                results.compare(first, second)

    def test_given_double_counted_phase_when_reviewed_then_rejected(self):
        with self.assertRaises(ValueError):
            results.metal.timings(TIMES.replace("total15,1", "total15,3"), QUERIES)

    def test_given_all_routes_when_enumerated_then_each_detector_at_128(self):
        self.assertEqual(set(results.routes()), {
            ("plain", 64), ("plain", 128), ("plain", 256), ("initcheck", 128),
            ("memcheck", 128), ("racecheck", 128), ("synccheck", 128),
        })


if __name__ == "__main__":
    unittest.main()
