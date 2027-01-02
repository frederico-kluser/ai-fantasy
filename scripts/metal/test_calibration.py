"""CAL-02. Seal the adjustment, both validations and the paired opening."""
from dataclasses import replace
import json
import unittest
from unittest.mock import patch

import probe
import record
from suite import plan, sources
from test_suite import manifest


class Calibration(unittest.TestCase):
    def test_given_three_months_when_checking_then_keep_the_paired_day_last(self):
        case = plan('calibration')
        self.assertEqual((case.task, case.example, case.program),
                         ('CAL-02', 'check_calibration', 'parameters'))
        self.assertEqual(case.summary(), 'verified=3 dispatches_each=5427 rows=5427')
        self.assertEqual(case.expected.count(b'first=payment'), 9)
        self.assertEqual(case.expected.count(b'attempts=2 payroll=720,16666 full=stock,stock'), 3)
        for i, width in enumerate((64, 128, 256)):
            self.assertEqual(case.jobs.count((14, 1, width)), 1231)
            self.assertEqual(case.jobs.count((4, 1, width)), 578)
            jobs = case.jobs[i * 1809:(i + 1) * 1809]
            self.assertEqual(jobs[:4], ((14, 1, width),) * 4)
            self.assertEqual(jobs[4:42], jobs[-38:])
            self.assertEqual(jobs[4:593], jobs[593:1182])
            self.assertEqual(jobs[4:593], jobs[1182:1771])
            self.assertIn(f'contrast width={width} seed=98641 day=1 missing=40'.encode(),
                          case.expected)

    def test_given_the_wrong_consumer_when_reusing_parameters_then_reject_it(self):
        wrong = replace(plan('calibration'), example='check_parameters')
        with self.assertRaisesRegex(ValueError, 'calibration identity'):
            _ = wrong.program

    def test_given_changed_code_when_reading_a_month_then_check_every_program(self):
        case = plan('calibration')
        for name in ('parameters', 'quality', 'practice', 'bulletins', 'repair',
                     'households', 'shifts', 'authored', 'production', 'geography'):
            with self.subTest(name=name):
                data = manifest()
                data['kernels'][name]['entry'] = 'wrong'
                logs = {'probe/manifest.json': json.dumps(data)}
                self.assertRaisesRegex(ValueError, name, record.libraries, logs, case)

    def test_given_a_stale_manifest_when_probing_then_refuse_before_dispatch(self):
        data = manifest()
        data['kernels']['practice']['entry'] = 'wrong'
        with patch('probe.sys.argv', ['probe.py', 'calibration', 'unused']), \
             patch('probe.sys.platform', 'darwin'), patch('probe.verify'), \
             patch('probe.Path.mkdir'), patch('probe.identities'), \
             patch('probe.Path.read_bytes', return_value=json.dumps(data).encode()), \
             patch('probe.run', side_effect=AssertionError('unexpected dispatch')) as run:
            self.assertRaisesRegex(ValueError, 'practice', probe.main)
            run.assert_not_called()

    def test_given_adjustment_and_reporting_when_sealing_then_record_both(self):
        with patch('suite.subprocess.check_output', return_value=b'same'), \
             patch('suite.Path.read_bytes', return_value=b'same'):
            files = sources('calibration')
        for path in ('check_calibration.rs', 'check_households/map.rs',
                     'check_calibration/map.rs', 'check_calibration/indicators.rs',
                     'parameters/calibration.rs', 'repair/month.rs',
                     'repair/month/accounts.rs', 'households/diagnosis.rs',
                     'society/parameters.rs', 'society/quality.rs', 'metal/bridge.py'):
            self.assertIn('/' + path + '\n', files)
