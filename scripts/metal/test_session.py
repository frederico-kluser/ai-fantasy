"""UNI-03. Keep the consumer, dispatches and every dependency tied to the proof."""
import unittest

from suite import WIDTHS, plan
from test_services import ENTRIES, check_entries

REQUIRED = dict(ENTRIES, session='hc_society_v1', delegation='hc_society_v1')


class Session(unittest.TestCase):
    def test_given_a_local_session_when_scheduled_then_cover_all_three_contracts(self):
        case = plan('session')
        self.assertEqual((case.task, case.example), ('UNI-03', 'check_session'))
        for w in WIDTHS:
            calls = tuple(job for job in case.jobs if job[2] == w)
            self.assertEqual(len(calls), 132)
            self.assertEqual(calls.count((4, 1, w)), 13)
            self.assertEqual(calls.count((14, 1, w)), 118)
            self.assertEqual(calls[-1], (14, 5, w))
            self.assertIn(f'walk width={w} departure=111 pause=112 arrival=119'.encode(), case.expected)
            self.assertIn(f'resume width={w} obstruction=1 replay=same'.encode(), case.expected)
            self.assertIn(f'service width={w} hidden=confirmed unknown=refused'.encode(), case.expected)

    def test_given_reordered_libraries_when_reading_then_bind_each_entry_by_name(self):
        check_entries(REQUIRED, 'session', REQUIRED)

    def test_given_a_missing_entry_when_reading_then_reject_each_dependency(self):
        for name in REQUIRED:
            with self.subTest(name=name):
                entries = REQUIRED.copy()
                del entries[name]
                self.assertRaises(ValueError, check_entries, entries, 'session', REQUIRED)

    def test_given_a_swapped_entry_when_reading_then_reject_each_dependency(self):
        other = {'hc_history_v1': 'hc_society_v1', 'hc_society_v1': 'hc_history_v1'}
        for name, entry in REQUIRED.items():
            with self.subTest(name=name):
                entries = REQUIRED.copy()
                entries[name] = other[entry]
                self.assertRaises(ValueError, check_entries, entries, 'session', REQUIRED)
