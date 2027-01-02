"""Causal controls, exact call plan and dependencies of VIV-05."""
import json
import unittest
from unittest.mock import patch

import record
from suite import plan


class Bulletins(unittest.TestCase):
    def test_given_a_real_market_when_replaying_then_cover_speech_and_silence(self):
        case = plan('bulletins')
        self.assertEqual((case.task, case.example), ('VIV-05', 'check_bulletins'))
        for width in (64, 128, 256):
            self.assertIn(f'report width={width} people=100'.encode(), case.expected)
            self.assertIn(f'correction width={width} origins=1'.encode(), case.expected)
            self.assertIn(f'queries width={width} replay=equal'.encode(), case.expected)
            self.assertEqual(case.jobs.count((4, 1, width)), 12)
            self.assertEqual(case.jobs.count((14, 4, width)), 1)
            self.assertEqual(case.jobs.count((14, 1, width)), 19)

    def test_given_another_entry_when_linking_then_check_all_origins(self):
        names = ('bulletins', 'households', 'shifts', 'parameters', 'authored',
                 'history', 'geography', 'production')
        digests = {name: record.sha(name) for name in names}
        with patch.object(record, 'LIBRARIES', digests):
            for altered in names:
                with self.subTest(altered=altered):
                    entries = {n: {'library': v, 'entry': 'hc_society_v1' if n in names[:5]
                                   else 'hc_history_v1'} for n, v in digests.items()}
                    entries[altered]['entry'] = 'wrong'
                    logs = {'probe/manifest.json': json.dumps({'kernels': entries})}
                    self.assertRaises(ValueError, record.libraries, logs, plan('bulletins'))
