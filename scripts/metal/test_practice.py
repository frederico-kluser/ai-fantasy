"""OFC-01. Lock the MEN-07 control and physical evidence dependencies."""
import json
import unittest
from unittest.mock import patch

import record
from suite import ROOT, WIDTHS, plan

ENTRIES = {k: 'hc_society_v1' for k in ('parameters', 'authored', 'practice', 'biography', 'recall')}
ENTRIES['history'] = 'hc_history_v1'


def verify(entries):
    libraries = {k: record.sha(k) for k in ENTRIES}
    kernels = {k: {'library': libraries[k]} for k in reversed(ENTRIES)}
    for name, entry in entries.items():
        kernels[name]['entry'] = entry
    data = json.dumps({'kernels': kernels})
    embedded = ''.join(f'{k} {v} embedded=1\n' for k, v in libraries.items())
    logs = {
        'probe/manifest.json': data,
        'probe.log': embedded + 'worker ' + record.sha('worker'),
        'meter/margins.identities': embedded + 'manifest ' + record.sha(data),
        'audit/worker.sha256': record.sha('worker'),
        'probe/identities.txt': ''.join(f'{v} {k}.metallib\n' for k, v in libraries.items()),
    }
    with patch.object(record, 'LIBRARIES', libraries):
        record.libraries(logs, plan('practice'))


class Practice(unittest.TestCase):
    def test_given_men_07_when_scheduling_then_freeze_the_feedback_and_certification(self):
        case = plan('practice')
        self.assertEqual((case.task, case.example), ('OFC-01', 'check_practice'))
        vector = (ROOT / 'eval/native/skill.txt').read_text().splitlines()[0]
        self.assertIn('3 3 2 85640 10 2 8000', vector)
        self.assertIn('4 3 2 85670 10 2 8000', vector)
        self.assertIn('85670 4 -1 3140', vector)
        for width in WIDTHS:
            jobs = [j for j in case.jobs if j[2] == width]
            self.assertEqual((len(jobs), sum(n for _, n, _ in jobs)), (64, 73))
            clocks = [i + 1 for i, (j, _, _) in enumerate(jobs) if j == 4]
            self.assertEqual(clocks, [5, 9, 25, 54, 59])
            self.assertEqual(jobs[-1], (14, 10, width))
            self.assertIn(f'practice width={width} dex=2000,2600,3140'.encode(), case.expected)
            self.assertIn(b'episodes=65,68 overflow=denied history=checked', case.expected)
            self.assertIn(f'pause width={width} short=3116 long=2420'.encode(), case.expected)

    def test_given_reordered_libraries_when_recording_then_match_by_name(self):
        verify(ENTRIES)

    def test_given_a_missing_entry_when_recording_then_check_all_six_modules(self):
        for k in ENTRIES:
            with self.subTest(name=k):
                current = ENTRIES.copy()
                del current[k]
                self.assertRaisesRegex(ValueError, k + ' entry', verify, current)

    def test_given_swapped_entries_when_recording_then_check_all_six_modules(self):
        swapped = {'hc_history_v1': 'hc_society_v1', 'hc_society_v1': 'hc_history_v1'}
        for k, entry in ENTRIES.items():
            with self.subTest(name=k):
                current = {**ENTRIES, k: swapped[entry]}
                self.assertRaisesRegex(ValueError, k + ' entry', verify, current)
