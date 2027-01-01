"""Offline checks for the physical evidence readers. No worker is launched."""
import unittest
import probe
import record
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
    def test_given_biography_life_when_qualifying_then_cover_both_society_modules(self):
        case = plan('biography_life')
        self.assertEqual((case.task, case.example), ('VIV-02', 'check_biography_life'))
        modules = {name: {'entry': 'hc_society_v1'} for name in ('biography', 'recall')}
        record.check_society(modules, case)
        modules['recall']['entry'] = 'hc_history_v1'
        self.assertRaises(ValueError, record.check_society, modules, case)

    def test_given_an_existing_society_plan_when_verifying_then_preserve_the_exact_entry(self):
        case = plan('recall')
        self.assertRaises(ValueError, record.check_society,
                          {'recall': {'entry': 'hc_history_v1'}}, case)

    def test_given_original_and_extended_histories_when_measuring_then_keep_separate_vectors(self):
        self.assertEqual(plan('biography').summary(), 'verified=3 dispatches_each=183 rows=183')
        self.assertEqual(plan('recall').summary(), 'verified=3 dispatches_each=177 rows=177')
        case = plan('biography_life')
        for width in (64, 128, 256):
            self.assertEqual(case.jobs.count((4, 1, width)), 30)
            self.assertEqual(case.jobs.count((14, 1, width)), 350)
        self.assertEqual(len(case.jobs), 1140)

    def test_given_a_second_branch_when_reopening_then_require_an_independent_replay(self):
        case = plan('biography_life')
        for width in (64, 128, 256):
            jobs = tuple(job for job, _, w in case.jobs if w == width)
            self.assertEqual(jobs[-87:], (4,) * 7 + (14,) * 77 + (4, 14, 14))
        self.assertEqual(case.expected.count(b'child=true reopened=2'), 3)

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
