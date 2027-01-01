"""Offline checks for the physical evidence readers. No worker is launched."""
import unittest
import probe
import margins
from unittest.mock import patch
from suite import Plan, geometry, plan, revision
from record import STAGES, check_trial, clean, safe_name, seal


DEVICE = "Metal device=Apple M1 job=14 rows=2 width=256"
SHADER = ("2027-01-01 00:00:00.000 hc-guard[42:17] Metal GPU Validation Enabled\n"
          "Metal shader_validation=enabled entry=hc_society_v1 width=256\n"
          + DEVICE + "\n")
JOBS = [(14, 2, 256)]


def sample():
    grant = 'Metal supervisor grant={} rss=1000 available=12000000000 elapsed_us={}'
    phase = ('Metal margin phase={} requested=24576 price=32768 live=24576 current=4096 '
             'delta=0 margin=12884897792 allocations=1')
    lines = [
        grant.format(1, 10),
        'Metal context=2048 baseline=4096 recommended=12884901888 max=1073741824 pipeline=4096 queue=4096',
        grant.format(2, 20), phase.format('upload'), grant.format(3, 30),
        'Metal margin command_us=1', phase.format('complete'), phase.format('download'),
        'Metal margin after=4096 margin=12884897792 allocations=1',
        grant.format(96, 40), grant.format(5, 50), DEVICE,
    ]
    return '\n'.join(lines) + '\n'


class Evidence(unittest.TestCase):
    def test_given_detached_revision_when_checking_then_use_the_original_base(self):
        base = 'a' * 40
        ids = f"{base}\n{'b' * 40}\n{'c' * 40}\n"
        with patch('suite.git', side_effect=['', ids, '']) as git:
            self.assertEqual(revision(base), ids)
            git.assert_any_call('rev-parse', base, 'HEAD', 'HEAD^{tree}')

    def test_given_swapped_evidence_when_attaching_then_reject_changed_logs(self):
        case = Plan('agenda', 'FUT-01', 'check_agenda', tuple(JOBS), b'OK\n')
        logs = {'ids': 'test\n', 'sources': 'inputs\n', 'probe.log': case.summary()}
        trial = 'test\ninputs\n--example check_agenda\n' + ''.join(s + '=ok\n' for s in STAGES)
        trial += seal(logs) + 'complete=ok\n'
        check_trial(logs, case, trial)
        self.assertRaises(ValueError, check_trial, dict(logs, extra='data'), case, trial)

    def test_given_source_code_when_attaching_then_reject(self):
        self.assertRaises(ValueError, safe_name, 'first/plan.py')

    def test_given_society_when_measured_then_require_readback(self):
        self.assertEqual(margins.validate(DEVICE, sample())['price_peak'], 32768)

    def test_given_an_incomplete_transfer_when_measured_then_reject(self):
        lines = sample().splitlines(keepends=True)
        self.assertRaises(ValueError, margins.validate, DEVICE, ''.join(lines[:9] + lines[10:]))

    def test_given_a_wrong_page_price_when_measured_then_reject(self):
        altered = sample().replace('price=32768', 'price=16384')
        self.assertRaises(ValueError, margins.validate, DEVICE, altered)

    def test_given_society_when_validating_then_bind_job_and_entry(self):
        probe.validate('instrumented', SHADER, JOBS)

    def test_given_another_library_when_validating_then_reject(self):
        altered = SHADER.replace('hc_society_v1', 'hc_history_v1')
        self.assertRaises(ValueError, probe.validate, 'instrumented', altered, JOBS)

    def test_given_an_extra_row_when_validating_then_reject(self):
        self.assertRaises(ValueError, probe.validate, 'plain', (DEVICE + '\n') * 2, JOBS)

    def test_given_a_full_group_when_pricing_then_charge_padded_rows(self):
        self.assertEqual(geometry(14, 1025, 64), ('hc_society_v1', 12_595_200))

    def test_given_an_unknown_job_when_pricing_then_reject(self):
        self.assertRaises(ValueError, geometry, 15, 1, 128)

    def test_given_a_relative_module_when_selecting_then_reject(self):
        self.assertRaises(ValueError, plan, '../agenda')

    def test_given_previous_attempts_when_attaching_then_keep_log_names(self):
        self.assertEqual(safe_name('first/probe/plain.err'), 'first/probe/plain.err')

    def test_given_a_parent_path_when_attaching_then_reject(self):
        self.assertRaises(ValueError, safe_name, '../first/plain.err')

    def test_given_a_secret_when_attaching_then_reject(self):
        self.assertRaises(ValueError, clean, "password" + "=example", "status.log")

    def test_given_an_empty_failure_log_when_attaching_then_preserve(self):
        self.assertEqual(clean('', 'failed.log'), '')


if __name__ == '__main__':
    unittest.main()
