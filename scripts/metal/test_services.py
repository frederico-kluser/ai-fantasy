"""UNI-02. The controlled service runs identically on all three widths."""
import unittest

from suite import WIDTHS, plan


class Services(unittest.TestCase):
    def test_given_a_round_trip_when_scheduled_then_include_both_presentations(self):
        case = plan('services')
        self.assertEqual((case.task, case.example), ('UNI-02', 'check_services'))
        for width in WIDTHS:
            calls = tuple(job for job in case.jobs if job[2] == width)
            self.assertEqual(len(calls), 121)
            self.assertEqual(calls.count((4, 1, width)), 29)
            self.assertEqual(calls.count((14, 1, width)), 91)
            self.assertEqual(calls[-1], (14, 5, width))
            self.assertIn(f'service width={width} market=34 workshop=36'.encode(), case.expected)
            self.assertIn(f'closure width={width} wait=6 return=38'.encode(), case.expected)
            self.assertIn(f'paid width={width} stopped=27 wait=4 back=38'.encode(), case.expected)
            self.assertIn(f'visibility width={width} same=3'.encode(), case.expected)
