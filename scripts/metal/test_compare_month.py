"""A single qualification cannot establish the common monthly village."""
from dataclasses import replace
from io import StringIO
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch
import unittest

import margins
import record
import suite
import compare_month
from delivery import PARTS
from observations import SHARED
from test_month import PROGRAMS
from test_observations import CASE, logs_for, populate


class Receipts(unittest.TestCase):
    def setUp(self):
        files = {key: (57, str(i) * 64) for i, key in enumerate(PARTS)}
        common = {key: (99, str(i) * 64) for i, key in enumerate(SHARED)}
        ids = ('a' * 40, 'b' * 40, 'c' * 40)
        self.a = compare_month.Result('autonomy', ids, files, {**common, 'autonomy': (117, 'e' * 64)})
        self.b = compare_month.Result('continuation', ids, files, {**common, 'blocked': (118, 'f' * 64)})

    def test_given_different_endings_when_linking_then_only_the_common_outcome_must_match(self):
        report = compare_month.compare(self.a, self.b)
        self.assertEqual(report.count('pair file '), 5)
        self.assertEqual(report.count('pair cut '), 3)
        self.assertIn('pair cut arrival ', report)

    def test_given_another_base_revision_or_tree_when_linking_then_reject(self):
        for n in range(3):
            ids = list(self.b.ids)
            ids[n] = 'e' * 40
            self.assertRaises(ValueError, compare_month.compare, self.a, replace(self.b, ids=tuple(ids)))

    def test_given_another_installation_when_linking_then_reject(self):
        for part in PARTS:
            changed = {**self.b.files, part: (58, self.b.files[part][1])}
            self.assertRaises(ValueError, compare_month.compare, self.a, replace(self.b, files=changed))

    def test_given_another_journey_when_linking_then_reject_every_shared_cut(self):
        for key in SHARED:
            changed = {**self.b.cuts, key: (99, 'a' * 64)}
            self.assertRaises(ValueError, compare_month.compare, self.a, replace(self.b, cuts=changed))

    def test_given_one_plan_when_presented_twice_then_reject(self):
        self.assertRaises(ValueError, compare_month.compare, self.a, self.a)
        self.assertRaises(ValueError, compare_month.compare, self.b, self.a)

    def test_given_independent_build_locations_when_reading_then_verify_each_original_trial(self):
        logs = logs_for(CASE)
        with patch('record.capture', return_value=logs), patch('record.verify', return_value=self.a.ids), \
             patch('record.read', return_value='trial'), patch('record.check_trial') as trial, \
             patch('record.libraries') as libs, patch('record.verify_modes') as modes, \
             patch('record.controls') as controls, patch('delivery.records', return_value={'plain': self.a.files}):
            with TemporaryDirectory() as path:
                result = compare_month.load('autonomy', path)
        self.assertEqual(result.files, self.a.files)
        trial.assert_called_once()
        libs.assert_called_once()
        modes.assert_called_once()
        controls.assert_called_once()

    def test_given_a_complete_pass_when_capturing_then_emit_the_measurements_before_disposal(self):
        flags = {}
        output = StringIO()

        def consumer(_, env, *_streams):
            roots = [Path(env['HC_DELIVERY' + suffix]) for suffix in ('_64', '_128', '')]
            populate(CASE, Path(env['HC_OBSERVATIONS']), roots)
            return 0

        with patch('margins.run_command', side_effect=consumer), patch('delivery.seal', return_value=[]):
            result = margins.run_mode(CASE, 'balance', PROGRAMS + ('autonomy',), flags, (None, None, output))
        self.assertEqual(result, 0)
        self.assertIn('observation autonomy balance 64 news delta=-2 accepted=1\n', output.getvalue())
        self.assertFalse(Path(flags['HC_OBSERVATIONS']).exists())

    def test_given_a_corrupted_observation_when_sealing_then_refuse_before_the_trial(self):
        logs = logs_for(CASE)
        logs['probe.log'] = logs['probe.log'].replace('delta=-2', 'delta=-1', 1)
        with patch('record.capture', return_value=logs), patch('record.verify'), \
             patch('record.libraries'), patch('record.verify_modes'), patch('record.seal') as seal, \
             patch('sys.stdout', new_callable=StringIO):
            self.assertRaises(ValueError, record.main, 'autonomy', '/first/proof', '--seal')
        seal.assert_not_called()
