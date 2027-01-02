"""VIV-03. Verify the schedule, all its dispatch groups and their dependencies."""
import json
import unittest
from unittest.mock import patch

import record
from suite import plan


class Shifts(unittest.TestCase):
    def test_given_shifts_when_measuring_then_cover_the_three_widths_and_all_branches(self):
        case = plan('shifts')
        self.assertEqual((case.task, case.example), ('VIV-03', 'check_shifts'))
        for width in (64, 128, 256):
            self.assertIn(f'shifts width={width} people=100'.encode(), case.expected)
            self.assertIn(f'contracts width={width} rehired=1 failed=1'.encode(), case.expected)
            self.assertIn(f'change width={width} permuted=equal'.encode(), case.expected)
            self.assertEqual(case.jobs.count((14, 4, width)), 1)
            self.assertEqual(case.jobs.count((14, 1, width)), 26)
            self.assertEqual(case.jobs.count((4, 1, width)), 35)
        self.assertEqual(case.expected.count(b'next_day_hungry=100'), 3)

    def test_given_another_entry_when_reading_shifts_then_check_every_dependency(self):
        names = ('shifts', 'parameters', 'authored', 'history', 'geography', 'production')
        digests = {name: record.sha(name) for name in names}
        with patch.object(record, 'LIBRARIES', digests):
            for altered in names:
                with self.subTest(altered=altered):
                    entries = {n: {'library': v, 'entry': 'hc_society_v1' if n in names[:3]
                                   else 'hc_history_v1'} for n, v in digests.items()}
                    entries[altered]['entry'] = 'wrong'
                    logs = {'probe/manifest.json': json.dumps({'kernels': entries})}
                    self.assertRaises(ValueError, record.libraries, logs, plan('shifts'))
