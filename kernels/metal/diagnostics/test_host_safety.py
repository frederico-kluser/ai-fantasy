"""Refuse false claims about heap, descriptors and stopped workers."""
import unittest
from trace_host import accept_heap, grants, validate, paired, verify_memory


class Host(unittest.TestCase):
    def setUp(self):
        self.good = "Metal heap role=worker blocks=2 bytes=33 frees=2 released=33 cache=0 closed=true reaped=true"
        self.parent = self.good.replace('worker', 'parent')

    def test_given_an_extra_cache_at_the_parent_then_refuse(self):
        self.assertFalse(accept_heap(self.parent.replace("cache=0", "cache=2")))

    def test_given_a_cache_pair_on_the_worker_then_accept(self):
        self.assertTrue(accept_heap(self.good.replace("cache=0", "cache=2")))

    def test_given_a_single_unnamed_descriptor_on_the_worker_then_refuse(self):
        self.assertFalse(accept_heap(self.good.replace("cache=0", "cache=1")))

    def test_given_retained_bytes_when_counts_match_then_fail(self):
        self.assertFalse(accept_heap(self.good.replace('released=33','released=32')))

    def test_given_live_children_when_reading_a_report_then_fail(self):
        self.assertFalse(accept_heap(self.parent.replace('reaped=true','reaped=false')))

    def test_given_open_descriptor_when_finalizing_then_fail(self):
        self.assertFalse(accept_heap(self.parent.replace('closed=true','closed=false')))

    def test_given_valid_totals_when_recorded_then_accept(self):
        self.assertTrue(accept_heap(self.good))

    def test_given_two_balanced_logs_without_work_when_checking_memory_then_fail(self):
        with self.assertRaises(ValueError):
            verify_memory([self.good, self.parent], 0, ['metal-memory', '257', '64'])

    def test_given_a_moved_total_when_pairing_the_session_then_fail(self):
        with self.assertRaises(ValueError):
            paired([self.good, 'device', self.parent], ['device'])

    def test_given_missing_process_when_summarizing_then_fail(self):
        with self.assertRaises(ValueError):
            validate([self.good,self.parent], 0, False)

    def test_given_duplicate_parent_when_summarizing_then_fail(self):
        with self.assertRaises(ValueError):
            validate([self.good,self.parent,self.parent], 0, False)

    def test_given_forged_stop_when_grants_are_wrong_then_fail(self):
        self.assertFalse(grants(["Metal supervisor grant=5 rss=1024 available=14000000000 elapsed_us=1"]))

    def test_given_generic_rejection_when_injecting_then_fail(self):
        with self.assertRaises(ValueError):
            validate([self.good,self.parent,"(Dispatch)"], 1, True)


if __name__ == "__main__":
    unittest.main()
