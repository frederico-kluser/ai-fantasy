"""Host checks for the isolated Metal balance collector."""
from subprocess import CompletedProcess
import hashlib
import unittest

import trace_balance

from trace_balance import REJECTION, check, arena, history, pressure, reader, validate

METER = ("Metal balance job=9 rows=257 width=64 held=false pool=5/5 device=1/1 data=1/1 "
         "library=1/1 function=1/1 pipeline=1/1 queue=4/4 retain=0/0 bytes=0/0 length=6/6 "
         "command=4/4 compute=3/3 blit=0/0 submitted=3 completed=3 empty=1 discarded=0 open=0")
PRESSURE = (
    "Metal pressure width=64 case=1 reason=Vram sent=46 confirmed=46 pending=0 root=1 revision=2 denied=1 "
    "grant_us=100 ack_us=102 max_us=10 stop_us=110 exit_us=120 killed=false injected_vram_bytes=2147483647"
)


class Images(unittest.TestCase):
    def setUp(self):
        names = ("village", "advance", "memory", "dispatch", "draws", "history", "resident")
        self.data = [(name, name.encode()) for name in names]
        self.pins = {name: hashlib.sha256(raw).hexdigest() for name, raw in self.data}
        self.binary = b" ".join(raw for _, raw in self.data)

    def test_given_seven_pinned_libraries_when_embedded_then_the_worker_passes(self):
        trace_balance.check_images(self.binary, self.data, self.pins)

    def test_given_no_resident_when_recording_then_reject_the_incomplete_set(self):
        with self.assertRaises(ValueError):
            trace_balance.check_images(self.binary, self.data[:-1], self.pins)

    def test_given_two_paths_with_one_name_when_recording_then_reject(self):
        with self.assertRaises(ValueError):
            trace_balance.check_images(self.binary, self.data + self.data[:1], self.pins)

    def test_given_a_repeated_image_when_embedded_then_reject(self):
        with self.assertRaises(ValueError):
            trace_balance.check_images(self.binary + b"resident", self.data, self.pins)

    def test_given_a_substituted_image_when_embedded_then_reject(self):
        changed = self.data[:-1] + [("resident", b"stranger")]
        with self.assertRaises(ValueError):
            trace_balance.check_images(self.binary + b"stranger", changed, self.pins)


class Balance(unittest.TestCase):
    def test_given_reader_when_matching_then_report_each_book(self):
        self.assertEqual(reader(64), METER)

    def test_given_a_live_reference_when_total_matches_another_class_then_reject(self):
        forged = METER.replace("data=1/1", "data=1/0").replace("queue=4/4", "queue=4/5")
        with self.assertRaises(ValueError):
            check([METER], forged)

    def test_given_repeated_record_when_checking_then_reject(self):
        with self.assertRaises(ValueError):
            check([METER], METER + "\n" + METER)

    def test_given_missing_width_when_checking_then_reject(self):
        with self.assertRaises(ValueError):
            check([METER], "")

    def test_given_a_rejected_observation_when_reading_then_no_pressure_series_is_required(self):
        text = "\n".join(["Metal device=Apple M1 job=9 rows=257 width=64",
                          METER, "Metal balance fault=twice rejected=identity", REJECTION,
                          REJECTION.replace("Verification", "Dispatch")])
        validate("twice", CompletedProcess([], 1, "", text), [METER])

    def test_given_partial_when_recording_then_no_pressure_series_is_required(self):
        lines = ["Metal balance partial=2", METER]
        check(lines, "\n".join(lines))

    def test_given_wrong_machine_when_recording_then_reject(self):
        text = "Metal device=Other job=9 rows=257 width=64\n" + METER
        with self.assertRaises(ValueError):
            validate("reader-64", CompletedProcess([], 0, "", text), [METER])

    def test_given_history_when_recording_then_count_externally_stopped_workers(self):
        rows = history()
        self.assertEqual(len(rows), 66)
        self.assertEqual(sum("held=true" in row for row in rows), 3)
        self.assertIn("open=4", rows[3])

    def test_given_abort_when_prior_to_held_then_reject(self):
        with self.assertRaises(ValueError):
            pressure(PRESSURE)

    def test_given_arena_when_retaining_queue_then_count_each_loan(self):
        line = arena(256)
        self.assertIn("queue=8/8 retain=10002/10002", line)
        self.assertIn("command=10009/10009", line)


if __name__ == "__main__":
    unittest.main()
