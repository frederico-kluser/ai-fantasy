"""Synthetic cuts and signed counters only. The physical collector uses the same checks."""
from pathlib import Path
from struct import pack
import os
import unittest

import suite
import delivery
import observations


CASE = suite.plan('autonomy')
METRICS = b'time first_ns=0\ntime first_ns=13\nnews delta=-2 accepted=1\n'
WORLD = b'HCU1LE\r\n' + bytes(24)
HEADER = b'HCU1LE\r\n' + pack('<QQII', 0x4558453032000002, 0, 1, len(WORLD))


def write(path, body):
    path.write_bytes(body)
    path.chmod(0o600)


def populate(case, path, roots):
    names = ('midnight', 'pending', 'arrival', 'autonomy' if case.name == 'autonomy' else 'blocked')
    for width, root in zip(suite.WIDTHS, roots, strict=True):
        (root / 'A').mkdir(mode=0o700)
        write(root / 'A/world.hcu', WORLD)
        write(path / f'{width}.txt', METRICS)
        for key in names:
            write(path / f'{width}-{key}.hcu', HEADER + WORLD + pack('<II', 2, 16) + key.encode() + bytes(25))


def fixture(case, kind):
    with delivery.storage(case, 'balance', {}) as destination:
        populate(case, destination.observations, destination.roots)
        return observations.capture(case, destination, kind)


def logs_for(case):
    records = {key: fixture(case, key) for key in delivery.MODES}
    first = records['plain'] + records['instrumented'] + records['balance']
    return {'probe.log': '\n'.join(first) + '\n', 'meter/margins.log': '\n'.join(records['margins']) + '\n'}


class Observations(unittest.TestCase):
    def test_given_a_month_when_measuring_then_use_a_fresh_private_observation_directory(self):
        flags = {}
        with delivery.storage(CASE, 'balance', flags) as destination:
            root = Path(flags['HC_OBSERVATIONS'])
            self.assertEqual(destination.observations, root)
            self.assertEqual(root.resolve(), root)
            self.assertEqual(root.stat().st_mode & 0o777, 0o700)
            self.assertNotIn(suite.ROOT, root.parents)
            self.assertFalse(list(root.iterdir()))
        self.assertFalse(root.exists())

    def test_given_the_package_test_when_measuring_then_keep_the_original_environment(self):
        flags = {}
        with delivery.storage(suite.plan('package'), 'balance', flags):
            self.assertNotIn('HC_OBSERVATIONS', flags)

    def test_given_real_clock_variation_when_checking_then_preserve_the_time_series(self):
        logs = logs_for(CASE)
        self.assertIn('observation autonomy plain 64 time first_ns=0\n', logs['probe.log'])
        self.assertIn('checkpoint autonomy plain 64 pending ', logs['probe.log'])
        logs['probe.log'] = logs['probe.log'].replace('first_ns=0', 'first_ns=18', 1)
        self.assertEqual(set(observations.verify(logs, CASE)), {'arrival', 'midnight', 'pending', 'autonomy'})

    def test_given_a_different_counter_width_or_plan_when_rereading_then_refuse(self):
        logs = logs_for(CASE)
        for old, new in [('delta=-2', 'delta=-1'), (' 128 time ', ' 64 time '),
                         ('autonomy plain', 'continuation plain'), ('time first_ns=13', 'time other_ns=13'),
                         ('checkpoint autonomy plain 64', 'checkpoint autonomy plain 128')]:
            changed = logs['probe.log'].replace(old, new, 1)
            self.assertRaises(ValueError, observations.verify, {**logs, 'probe.log': changed}, CASE)

    def test_given_a_wrongly_formed_measurement_when_collecting_then_refuse(self):
        with delivery.storage(CASE, 'balance', {}) as d:
            populate(CASE, d.observations, d.roots)
            for bad in (b'news a=1 a=1\n', b'news x=0.5\n', b'x y=1', b'x q=2\r\n',
                        b'foo @x=2\n', b'1bad x=2\n', b'x path=/test\n', b'news x=9\x00\n'):
                write(d.observations / '64.txt', METRICS + bad)
                self.assertRaises(ValueError, observations.capture, CASE, d, 'balance')

    def test_given_a_linked_or_foreign_cut_when_collecting_then_refuse(self):
        with delivery.storage(CASE, 'balance', {}) as d:
            populate(CASE, d.observations, d.roots)
            path = d.observations / '64-pending.hcu'
            write(path, HEADER + b'wrong village' + bytes(80))
            self.assertRaises(ValueError, observations.capture, CASE, d, 'balance')
            path.unlink()
            os.link(d.observations / '128-pending.hcu', path)
            self.assertRaises(ValueError, observations.capture, CASE, d, 'balance')

    def test_given_extra_or_missing_files_when_collecting_then_refuse(self):
        with delivery.storage(CASE, 'balance', {}) as d:
            populate(CASE, d.observations, d.roots)
            orphan = d.observations / '256-blocked.hcu'
            write(orphan, WORLD)
            self.assertRaises(ValueError, observations.capture, CASE, d, 'balance')
            orphan.unlink()
            (d.observations / '128.txt').unlink()
            self.assertRaises(ValueError, observations.capture, CASE, d, 'balance')

    def test_given_different_totals_when_all_meter_widths_agree_then_still_reject(self):
        logs = logs_for(CASE)
        value = logs['meter/margins.log'].replace('accepted=1', 'accepted=0')
        self.assertRaises(ValueError, observations.verify, {**logs, 'meter/margins.log': value}, CASE)

    def test_given_a_different_checkpoint_when_measuring_margins_then_reject(self):
        case = suite.plan('continuation')
        logs = logs_for(case)
        cuts = observations.verify(logs, case)
        sha = cuts['blocked'][1]
        value = logs['meter/margins.log'].replace(sha, 'f' * 64)
        self.assertRaises(ValueError, observations.verify, {**logs, 'meter/margins.log': value}, case)
