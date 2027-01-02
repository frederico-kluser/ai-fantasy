"""UNI-02. The controlled service runs identically on all three widths."""
import json
import unittest
from unittest.mock import patch

from suite import WIDTHS, plan
import record


ENTRIES = {
    'geography': 'hc_history_v1',
    'services': 'hc_society_v1',
    'agenda': 'hc_society_v1',
    'appraisal': 'hc_society_v1',
    'goals': 'hc_society_v1',
    'pickup': 'hc_society_v1',
}


def check_entries(entries, case='services', expected=ENTRIES):
    digests = {name: record.sha(name) for name in expected}
    kernels = {name: {'library': digests[name]} for name in reversed(digests)}
    for name, entry in entries.items():
        kernels[name]['entry'] = entry
    manifest = json.dumps({'kernels': kernels})
    embedded = ''.join(f'{name} {digest} embedded=1\n' for name, digest in digests.items())
    logs = {
        'probe/manifest.json': manifest,
        'probe.log': embedded + 'worker ' + record.sha('worker'),
        'meter/margins.identities': embedded + 'manifest ' + record.sha(manifest),
        'audit/worker.sha256': record.sha('worker'),
        'probe/identities.txt': ''.join(f'{v} {k}.metallib\n' for k, v in digests.items()),
    }
    with patch.object(record, 'LIBRARIES', digests):
        record.libraries(logs, plan(case))


class Services(unittest.TestCase):
    def test_given_reordered_libraries_when_recording_then_match_by_name(self):
        check_entries(ENTRIES)

    def test_given_missing_entry_when_recording_then_reject_each_dependency(self):
        for name in ENTRIES:
            with self.subTest(name=name):
                entries = ENTRIES.copy()
                del entries[name]
                self.assertRaises(ValueError, check_entries, entries)

    def test_given_wrong_entry_when_recording_then_reject_each_dependency(self):
        swapped = {'hc_history_v1': 'hc_society_v1', 'hc_society_v1': 'hc_history_v1'}
        for name, entry in ENTRIES.items():
            with self.subTest(name=name):
                entries = ENTRIES.copy()
                entries[name] = swapped[entry]
                self.assertRaises(ValueError, check_entries, entries)

    def test_given_a_round_trip_when_scheduled_then_include_both_presentations(self):
        case = plan('services')
        self.assertEqual((case.task, case.example), ('UNI-02', 'check_services'))
        for width in WIDTHS:
            calls = tuple(job for job in case.jobs if job[2] == width)
            self.assertEqual(len(calls), 121)
            self.assertEqual(calls.count((4, 1, width)), 29)
            self.assertEqual(calls.count((14, 1, width)), 91)
            self.assertEqual(calls[-1], (14, 5, width))
            self.assertIn(f'service width={width} market=34 workshop=36'.encode(), case.expected)
            self.assertIn(f'closure width={width} wait=6 return=38'.encode(), case.expected)
            self.assertIn(f'paid width={width} stopped=27 wait=4 back=38'.encode(), case.expected)
            self.assertIn(f'visibility width={width} same=3'.encode(), case.expected)
