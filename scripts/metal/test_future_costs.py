"""FUT-16 offline evidence tests. Never build or launch any executable."""
from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path
from unittest.mock import patch
from tempfile import TemporaryDirectory
import unittest

from suite import ROOT
from test_suite import DEVICE, JOBS, sample
import future_costs as costs
import measure_futures as meter

SCALE = ('scale', 2, 100, 30, 'fair', 600, 9000)
PAUSE = ('pause', 0, 0, 0, 'na', 0, 0)
ONE = (DEVICE + '\nFUT dispatch_ns=4000 gate_ns=20 copy_ns=30 send_ns=250 read_ns=200\n')
TRACE = ('FUT begin=scale\n' + ONE * 2 + 'FUT end=scale elapsed_ns=10000\n'
         'FUT begin=pause\nFUT end=pause elapsed_ns=100\n')
JOURNAL = sample() * 2


def parse(text=TRACE, journal=JOURNAL, total=11000, groups=(SCALE, PAUSE)):
    return costs.analyze(JOBS * 2, groups, text, journal, total)


class Futures(unittest.TestCase):
    def test_given_serial_bursts_when_measuring_then_separate_initial_use(self):
        self.assertEqual(costs.distribution([90, 1, 3, 2, 4]), (90, 4, 2.5, 4))
        self.assertEqual(costs.distribution([9]), (9, 0, None, None))
        self.assertEqual(costs.distribution([80, *range(1, 21)]), (80, 20, 10.5, 19))

    def test_given_multiple_dispatches_when_measured_then_sum_time_and_bound_peaks(self):
        run, pause = parse()
        self.assertEqual(run.elapsed, 10000)
        self.assertEqual(run.durations(), (8000, 40, 60, 500, 400))
        self.assertEqual(run.memory['price_peak'], 32768)
        self.assertEqual(run.memory['device_peak'], 4096)
        self.assertEqual(run.memory['margin_min'], 12884897792)
        self.assertEqual(run.memory['estimate'], 36864)
        self.assertEqual(pause.elapsed, 100)
        self.assertEqual(pause.dispatches, [])

    def test_given_one_second_when_scaling_then_rates_match_the_cost_plan(self):
        self.assertEqual(costs.rates(SCALE, 10**9), (2592000, 600, 15))
        self.assertEqual(costs.rates(PAUSE, 100), (None, None, None))
        empty = ('scale', 2, 100, 30, 'fair', 0, 200)
        self.assertEqual(costs.rates(empty, 10**9), (2592000, 0, None))

    def test_given_a_local_operation_when_reporting_then_no_device_allocation_is_added(self):
        text = costs.render(parse(), 11000)
        self.assertIn('pause', text)
        self.assertIn('scale', text)
        self.assertIn('32768', text)
        self.assertIn('12884897792', text)

    def test_given_a_shorter_history_when_estimating_growth_then_match_width_and_population(self):
        run, = parse(TRACE.split('FUT begin=pause')[0], groups=(SCALE,))
        short = ('scale', 2, 100, 10, 'fair', 180, 5100)
        first, = parse(TRACE.split('FUT begin=pause')[0], groups=(short,))
        self.assertIn('| 9000 | 3900 |', costs.scales([run, first]))
        first.width = 64
        self.assertNotIn('| 9000 | 3900 |', costs.scales([run, first]))

    def test_given_interleaved_widths_when_claiming_one_group_then_refuse(self):
        jobs = (*JOBS, (14, 2, 64))
        self.assertRaises(ValueError, list, costs.segments(jobs, (SCALE,)))

    def test_given_mixed_labels_when_validating_then_refuse(self):
        self.assertRaises(ValueError, parse, TRACE.replace('end=scale', 'end=query'))

    def test_given_truncated_or_duplicate_records_when_validating_then_refuse(self):
        self.assertRaises(ValueError, parse, TRACE[:-1])
        self.assertRaises(ValueError, parse, TRACE + ONE)
        self.assertRaises(ValueError, parse, TRACE.replace(ONE, '', 1))

    def test_given_inconsistent_duration_when_validating_then_refuse(self):
        self.assertRaises(ValueError, parse, TRACE.replace('ns=4000', 'ns=20'))
        self.assertRaises(ValueError, parse, TRACE.replace('ns=10000', 'ns=7000'))
        self.assertRaises(ValueError, parse, total=10000)

    def test_given_swapped_width_when_validating_then_refuse(self):
        self.assertRaises(ValueError, parse, TRACE.replace('width=256', 'width=128'))

    def test_given_an_unmetered_copy_when_validating_then_refuse(self):
        self.assertRaises(ValueError, parse, journal=JOURNAL.replace('grant=96', 'grant=95'))
        self.assertRaises(ValueError, parse, journal=JOURNAL + sample())

    def test_given_incomplete_schedule_when_validating_then_refuse(self):
        self.assertRaises(ValueError, parse, groups=(PAUSE,))
        self.assertRaises(ValueError, parse, groups=(SCALE, SCALE))
        self.assertRaises(ValueError, parse, groups=(('scale', 2, 100, -1, 'na', 0, 0),))

    def test_given_unmarked_setup_when_measuring_then_only_supervised_time_counts(self):
        setup = ('setup', 2, 0, 0, 'na', 0, 0)
        run, = parse(ONE * 2, groups=(setup,))
        self.assertEqual(run.elapsed, 8000)

    def test_given_mutated_diagnostic_when_verifying_then_refuse(self):
        seal = costs.seal(11000, 'identities', 'output', TRACE)
        self.assertEqual(costs.verify_seal(seal, 'identities', 'output', TRACE), 11000)
        self.assertRaises(ValueError, costs.verify_seal, seal, 'other', 'output', TRACE)
        self.assertRaises(ValueError, costs.verify_seal, seal, 'identities', 'wrong', TRACE)

    def test_given_fixed_plan_when_preflighting_then_only_the_disposable_copy_changes(self):
        with TemporaryDirectory() as stage:
            path = Path(stage)/'consumer.rs'
            path.write_text(meter.SAMPLE)
            plan = costs.plan('agenda')
            with patch.object(meter, 'CLIENT', path), patch.object(meter, 'plan', return_value=plan), \
                    patch.object(costs, 'schedule', return_value=(SCALE,)), redirect_stdout(StringIO()):
                self.assertEqual(meter.preflight(), plan)
            self.assertEqual(path.read_text(), meter.SAMPLE)

    def test_given_private_sources_when_metered_then_keep_all_checks_and_refuse_second_edit(self):
        with TemporaryDirectory() as directory:
            path = Path(directory)
            client = path / 'client.rs'
            client.write_text(meter.SAMPLE)
            driver = path / 'supervisor.rs'
            driver.write_text((ROOT / meter.SUPERVISOR).read_text())
            meter.patch(client, driver)
            self.assertIn('FUT begin=', client.read_text())
            self.assertIn('FUT dispatch_ns=', driver.read_text())
            self.assertIn('let _gate = gate()?;', driver.read_text())
            self.assertIn('exchange(&mut child, &bytes, limit)', driver.read_text())
            self.assertRaises(ValueError, meter.patch, client, driver)


if __name__ == '__main__':
    unittest.main()
