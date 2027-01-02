"""Admission checks for the CAL-01 physical proof."""
import json
import unittest
from unittest.mock import patch
import record
from suite import plan


class Parameters(unittest.TestCase):
    def test_given_village_parameters_when_measuring_then_bind_the_authoring_consumer(self):
        case = plan('parameters')
        self.assertEqual((case.task, case.example), ('CAL-01', 'check_parameters'))
        for width in (64, 128, 256):
            self.assertIn(f'village width={width} people=100'.encode(), case.expected)
            self.assertIn(f'needs width={width}'.encode(), case.expected)
            self.assertIn(f'parameters width={width}'.encode(), case.expected)
        self.assertEqual(case.expected.count(b'zero_site=refused'), 3)
        self.assertEqual({job for job, _, _ in case.jobs}, {14})
        for width in (64, 128, 256):
            jobs = tuple(job for job in case.jobs if job[2] == width)
            self.assertEqual(jobs, ((14, 1, width),) * 45 + ((14, 4, width),))

    def test_given_a_wrong_population_module_when_collecting_then_reject_the_manifest(self):
        entries = {'parameters': {'library': 'p', 'entry': 'hc_society_v1'},
                   'authored': {'library': 'a', 'entry': 'hc_history_v1'}}
        logs = {'probe/manifest.json': json.dumps({'kernels': entries})}
        with patch('record.LIBRARIES', {'parameters': 'p', 'authored': 'a'}):
            self.assertRaisesRegex(ValueError, 'authored entry', record.libraries,
                                   logs, plan('parameters'))
