"""Host-only checks for the two linked delivery runs."""
from dataclasses import replace
from pathlib import Path
from unittest.mock import patch
import unittest

import margins
import suite


CLIENT = Path('/external/release/examples/check_society')
WORKER = Path('/external/release/hc-guard')
PROGRAMS = CLIENT, WORKER, WORKER.with_name('hc-play'), CLIENT.with_name('hc_game')


class Orders(unittest.TestCase):
    def test_given_an_autonomous_month_when_repeating_then_use_the_published_geometry(self):
        case = suite.plan('autonomy')
        self.assertEqual(len(case.jobs), 5415)
        self.assertEqual(case.expected.count(b'news=confirmed focus=exact\n'), 3)
        self.assertEqual(case.expected.count(b'seed=98713 days=30 balances=30'), 3)
        for w in suite.WIDTHS:
            self.assertEqual(case.jobs.count((4, 1, w)), 564)
            self.assertEqual(case.jobs.count((14, 1, w)), 1241)
        self.assertEqual(case.jobs[9:591], case.jobs[632:1214])
        self.assertEqual(case.jobs[590], (14, 1, 64))
        self.assertEqual(case.jobs[591:610], case.jobs[613:632])
        self.assertEqual(case.jobs[610:613], ((14, 1, 64),) * 3)

    def test_given_the_first_pause_when_reopening_then_share_the_prefix_and_finish_both_branches(self):
        case = suite.plan('continuation')
        self.assertEqual(len(case.jobs), 6183)
        self.assertEqual(case.expected.count(b'branches=2 pending=exact replay=exact\n'), 3)
        self.assertEqual(case.expected.count(b'seed=98713 days=30'), 3)
        for w in suite.WIDTHS:
            self.assertEqual(case.jobs.count((4, 1, w)), 636)
            self.assertEqual(case.jobs.count((14, 1, w)), 1425)
        observed = suite.plan('autonomy').jobs[1214:1805]
        self.assertEqual(case.jobs[9:600], observed)
        self.assertEqual(case.jobs[600:879], observed[312:])
        self.assertEqual(case.jobs[879:2061], observed * 2)

    def test_given_a_society_plan_when_invoked_then_require_the_exact_selector(self):
        for name in ('autonomy', 'continuation'):
            case = suite.plan(name)
            self.assertTrue(case.packaged)
            self.assertEqual(case.task, 'MVP-01')
            self.assertEqual(case.example, 'check_society')
            self.assertEqual(suite.invocation(case, CLIENT, WORKER), PROGRAMS + (name,))
            self.assertTrue(margins.valid_pair(PROGRAMS + (name,)))
            self.assertRaises(ValueError, suite.invocation, replace(case, task='EXE-02'), CLIENT, WORKER)

    def test_given_an_ambiguous_selector_when_launching_then_reject_before_subprocess(self):
        with patch('margins.subprocess.Popen') as spawn:
            for args in (PROGRAMS, PROGRAMS + ('package',), PROGRAMS + ('../autonomy',),
                         PROGRAMS + ('autonomy', 'continuation'), PROGRAMS[:2]):
                self.assertRaises(ValueError, margins.run_command, args, {}, None, None)
            spawn.assert_not_called()

    def test_given_a_mismatched_plan_when_running_a_mode_then_reject_the_other_selector(self):
        case = suite.plan('autonomy')
        command = PROGRAMS + ('continuation',)
        with patch('margins.run_command') as spawn:
            self.assertRaises(ValueError, margins.run_mode, case, 'balance', command, {}, (None,) * 3)
            spawn.assert_not_called()

    def test_given_a_frozen_month_when_listing_then_bind_shared_sources_and_pair_verifier(self):
        with patch('suite.subprocess.check_output', return_value=b'same'), \
             patch('suite.Path.read_bytes', return_value=b'same'):
            files = suite.sources('continuation')
        self.assertEqual(len(files.splitlines()), len(set(files.splitlines())))
        for path in ('check_society.rs', 'check_package/client.rs', 'check_package/installation.rs',
                     'plans/continuation.py', 'compare_month.py', 'month_order.py', 'observations.py'):
            self.assertIn('/' + path + '\n', files)
