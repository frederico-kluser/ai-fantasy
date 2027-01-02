"""VIV-04. Keep the full month, all widths and authenticated dependencies."""
import json
import unittest
from unittest.mock import patch

import record
from suite import plan


class Households(unittest.TestCase):
    def test_given_two_months_when_measuring_then_cover_all_widths_and_receipts(self):
        case = plan('households')
        self.assertEqual((case.task, case.example), ('VIV-04', 'check_households'))
        for width in (64, 128, 256):
            self.assertIn(f'market width={width} days=30 homes=25'.encode(), case.expected)
            self.assertIn(f'compare width={width} periods=750'.encode(), case.expected)
            self.assertIn(f'pickup width={width} day=15'.encode(), case.expected)
            self.assertEqual(case.jobs.count((14, 4, width)), 1)
            self.assertEqual(case.jobs.count((14, 1, width)), 311)
            self.assertEqual(case.jobs.count((4, 1, width)), 372)
        self.assertEqual((len(case.jobs), sum(n for _, n, _ in case.jobs)), (2052, 2061))

    def test_given_a_wrong_entry_when_measuring_then_reject_every_substitution(self):
        names = ('households', 'shifts', 'parameters', 'authored', 'history', 'geography', 'production')
        digests = {name: record.sha(name) for name in names}
        with patch.object(record, 'LIBRARIES', digests):
            for altered in names:
                with self.subTest(altered=altered):
                    entries = {n: {'library': v, 'entry': 'hc_society_v1' if n in names[:4]
                                   else 'hc_history_v1'} for n, v in digests.items()}
                    entries[altered]['entry'] = 'wrong'
                    logs = {'probe/manifest.json': json.dumps({'kernels': entries})}
                    self.assertRaises(ValueError, record.libraries, logs, plan('households'))
