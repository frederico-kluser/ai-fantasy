"""EXE-01. Reject an incomplete restart matrix and incompatible device code."""
import json
import unittest

import record
import suite
from test_suite import manifest


class World(unittest.TestCase):
    def test_given_a_fresh_process_when_collecting_then_bind_the_correct_consumer(self):
        case = suite.plan('world')
        self.assertEqual((case.task, case.example, case.arguments), ('EXE-01', 'check_world', ()))
        self.assertEqual(case.program, 'futures')
        self.assertRaises(ValueError, suite.check_world, case.jobs[:-1])

    def test_given_old_program_identity_when_opening_then_refuse(self):
        case = suite.Plan('world', 'VIV-01', 'check_futures', (), b'')
        with self.assertRaises(ValueError):
            _ = case.program

    def test_given_foreign_entry_when_reading_then_reject_the_whole_trial(self):
        case = suite.plan('world')
        for name in ('biography', 'recall', 'session', 'delegation', 'futures', 'agenda', 'pickup'):
            with self.subTest(name=name):
                data = manifest()
                data['kernels'][name]['entry'] = 'hc_history_v1'
                logs = {'probe/manifest.json': json.dumps(data)}
                self.assertRaises(ValueError, record.libraries, logs, case)

    def test_given_a_different_kernel_source_when_reading_then_refuse(self):
        data = manifest()
        data['sources']['kernels/src/society/session.rs'] = '7' * 64
        logs = {'probe/manifest.json': json.dumps(data)}
        self.assertRaises(ValueError, record.libraries, logs, suite.plan('world'))
