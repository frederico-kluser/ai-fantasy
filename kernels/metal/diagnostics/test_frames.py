"""Synthetic records exercise validation only. No Metal calls."""
from unittest import TestCase, main

from collect import REJECTION, REPO
from frame_report import valid


def fixture():
    data = (REPO / "docs/evaluation/2026-12-31-vrm-06-gpu.txt").read_text().splitlines()
    start = next(i for i, line in enumerate(data)
                 if line.startswith("Metal capacity frames width=64 case=4 "))
    header = [
        '2026-12-31 12:00:00.001 hc-guard[256:234] Metal GPU Validation Enabled',
        'Metal supervisor grant=1 rss=1000 available=11100000000 elapsed_us=4',
        'Metal shader_validation=enabled entry=hc_memory_v1 width=64',
        'Metal context=65536 baseline=393216 recommended=12884901888 max=9534832640 '
        'pipeline=262144 queue=393216',
        'Metal supervisor grant=2 rss=1000 available=11100000000 elapsed_us=10',
    ]
    sample = 'width=64 case=4 live=3760 current=393216 delta=0 margin=12884508672 allocations=1 price=16384'
    lines = header + [
        'Metal hcq6 phase=reserve ' + sample,
        'Metal supervisor grant=15 rss=1000 available=11100000000 elapsed_us=12',
        'Metal access words=128 width=64 step=1 reads=20 writes=8 signal=0',
        'Metal hcq6 phase=count ' + sample,
        'Metal supervisor grant=16 rss=1000 available=11100000000 elapsed_us=14',
        'Metal access words=128 width=64 step=2 reads=128 writes=66 signal=3',
        'Metal hcq6 phase=emit ' + sample,
        'Metal hcq6 after=393216 width=64 case=4 margin=12884508672 allocations=1',
        'Metal supervisor grant=5 rss=1000 available=11100000000 elapsed_us=16',
        'Metal device=Apple M1 job=6 case=4 width=64',
        *data[start-1:start+1],
        'Metal access receipt=3',
        REJECTION,
    ]
    return '\n'.join(lines) + '\n'


class Reports(TestCase):
    def test_given_verified_duplicate_when_reading_then_require_the_exact_stop(self):
        self.assertTrue(valid(64, 4, 3, 1, fixture()))

    def test_given_no_fault_when_reading_then_require_clean_exit(self):
        text = fixture().replace('signal=3', 'signal=0').replace('receipt=3', 'receipt=0')
        self.assertTrue(valid(64, 4, 0, 0, text.removesuffix(REJECTION+'\n')))

    def test_given_generic_rejection_when_recording_then_fail(self):
        self.assertFalse(valid(64, 4, 3, 1, REJECTION+'\n'))

    def test_given_damaged_order_when_validating_then_reject(self):
        self.assertFalse(valid(64, 4, 3, 1, fixture().replace('step=1', 'step=2')))

    def test_given_wrong_signal_when_validating_then_reject(self):
        self.assertFalse(valid(64, 4, 3, 1, fixture().replace('signal=3', 'signal=1')))

    def test_given_live_buffer_after_exit_when_validating_then_reject(self):
        self.assertFalse(valid(64, 4, 3, 1, fixture().replace('after=393216', 'after=393217')))

    def test_given_truncated_frame_when_validating_then_reject(self):
        self.assertFalse(valid(64, 4, 3, 1, fixture().replace('hex=00', 'hex=')))

    def test_given_extra_output_when_validating_then_reject(self):
        self.assertFalse(valid(64, 4, 3, 1, fixture() + REJECTION + '\n'))

    def test_given_missing_layer_when_validating_then_reject(self):
        self.assertFalse(valid(64, 4, 3, 1, fixture().replace('enabled', 'disabled')))

    def test_given_underpriced_root_when_validating_then_reject(self):
        self.assertFalse(valid(64, 4, 3, 1, fixture().replace('live=3760', 'live=512')))


if __name__ == '__main__':
    main()
