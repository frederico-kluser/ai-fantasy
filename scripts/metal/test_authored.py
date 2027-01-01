"""UNI-01 matrix. The negative batch is separate from the typed calls."""
import unittest

from suite import WIDTHS, plan


class Authored(unittest.TestCase):
    def test_given_authored_when_scheduled_then_every_width_contains_refusals(self):
        case = plan('authored')
        self.assertEqual((case.task, case.example), ('UNI-01', 'check_authored'))
        for width in WIDTHS:
            calls = tuple(job for job in case.jobs if job[2] == width)
            self.assertEqual(calls, ((14, 1, width),) * 11 + ((14, 7, width),))
            self.assertIn(f'village width={width} people=100 fixed=2 generated=98'.encode(), case.expected)
            self.assertIn(f'refused width={width} beds=1 disconnected=2'.encode(), case.expected)
