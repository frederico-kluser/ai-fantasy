"""OFC-02. The service, schooling and household plan are one physical proof."""
import json
import unittest
import record
from suite import plan
from test_suite import manifest


class Repair(unittest.TestCase):
    def test_given_repair_when_qualifying_then_keep_every_width_and_control(self):
        case = plan('repair')
        self.assertEqual((case.task, case.example), ('OFC-02', 'check_repair'))
        self.assertEqual(case.summary(), 'verified=3 dispatches_each=342 rows=357')
        for width in (64, 128, 256):
            self.assertEqual(case.jobs.count((14, 4, width)), 1)
            self.assertEqual(case.jobs.count((14, 2, width)), 2)
            self.assertEqual(case.jobs.count((14, 1, width)), 67)
            self.assertEqual(case.jobs.count((4, 1, width)), 44)
            self.assertIn(f'use width={width} requests=1,2'.encode(), case.expected)
            self.assertIn(f'rivals width={width}'.encode(), case.expected)
            self.assertIn(f'practice width={width}'.encode(), case.expected)

    def test_given_corrupted_entry_when_measuring_then_reject_each_required_program(self):
        names = ('repair', 'practice', 'households', 'shifts', 'parameters', 'authored',
                 'biography', 'recall', 'history', 'production', 'geography')
        for name in names:
            with self.subTest(name=name):
                data = manifest()
                data['kernels'][name]['entry'] = 'unknown'
                logs = {'probe/manifest.json': json.dumps(data)}
                self.assertRaisesRegex(ValueError, name, record.libraries, logs, plan('repair'))

    def test_given_missing_entry_when_measuring_then_diagnose_the_absent_symbol(self):
        for name in ('practice', 'history'):
            with self.subTest(name=name):
                data = manifest()
                del data['kernels'][name]['entry']
                logs = {'probe/manifest.json': json.dumps(data)}
                self.assertRaisesRegex(ValueError, name, record.libraries, logs, plan('repair'))
