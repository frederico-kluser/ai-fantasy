"""The diagnostic must reproduce the sixteenth day in all three villages."""
import unittest
from suite import plan


class Diagnosis(unittest.TestCase):
    def test_given_a_missing_replay_when_checking_then_require_every_dispatch(self):
        case = plan('diagnosis')
        self.assertEqual((case.task, case.example, case.program),
                         ('VIV-07', 'check_diagnosis', 'households'))
        self.assertEqual(len(case.jobs), 3150)
        self.assertEqual(case.expected.count(b'recovered=equal'), 9)
        for width in (64, 128, 256):
            self.assertEqual(case.jobs.count((14, 1, width)), 474)
            self.assertEqual(case.jobs.count((4, 1, width)), 576)

    def test_given_a_different_consumer_when_loading_then_reject_the_identity(self):
        from dataclasses import replace
        wrong = replace(plan('diagnosis'), example='check_households')
        with self.assertRaisesRegex(ValueError, 'diagnostic identity'):
            _ = wrong.program
