"""OFC-03. Controlled service histories and a unique source of information."""
import json
import unittest
from unittest.mock import patch

import record
from suite import plan, sources
from test_suite import manifest


class Quality(unittest.TestCase):
    def test_given_three_tool_histories_when_replayed_then_keep_all_controls(self):
        case = plan('quality')
        self.assertEqual((case.task, case.example), ('OFC-03', 'check_quality'))
        self.assertEqual(case.summary(), 'verified=3 dispatches_each=654 rows=663')
        for width in (64, 128, 256):
            self.assertEqual(case.jobs.count((14, 4, width)), 1)
            self.assertEqual(case.jobs.count((14, 1, width)), 147)
            self.assertEqual(case.jobs.count((4, 1, width)), 70)
            self.assertIn(f'choice width={width} '.encode(), case.expected)
            self.assertIn(f'quality width={width} '.encode(), case.expected)
            self.assertIn(f'news width={width} '.encode(), case.expected)
            self.assertIn(b"unserved=no_fact", case.expected)

    def test_given_tampered_source_when_proving_quality_then_require_every_entry(self):
        names = ('quality', 'bulletins', 'repair', 'practice', 'households', 'shifts',
                 'parameters', 'authored', 'biography', 'recall', 'history',
                 'production', 'geography')
        for name in names:
            with self.subTest(name=name):
                data = manifest()
                data['kernels'][name]['entry'] = 'wrong'
                logs = {'probe/manifest.json': json.dumps(data)}
                self.assertRaisesRegex(ValueError, name, record.libraries, logs, plan('quality'))


    def test_given_a_conversation_when_sealing_then_include_the_workshop_and_the_consumer(self):
        with patch('suite.subprocess.check_output', return_value=b'same'), \
             patch('suite.Path.read_bytes', return_value=b'same'):
            records = sources('quality')
        for path in ('check_quality.rs', 'check_quality/indicators.rs',
                     'check_quality/news.rs', 'check_households/map.rs',
                     'repair/quality/conversation.rs', 'society/quality.rs',
                     'society/bulletins.rs', 'society/repair.rs', 'metal/bridge.py'):
            self.assertIn('/' + path + '\n', records)
