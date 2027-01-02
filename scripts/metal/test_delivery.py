"""Offline controls over inert binary and world fixtures."""
from pathlib import Path
import os
import tempfile
import unittest
from unittest.mock import patch

import suite
import delivery

CASE = suite.plan('package')
MACH = bytes.fromhex('cffaedfe0c0000010000000002000000') + bytes(16)
WORLD = b'HCU1LE\r\nfixture'


class Delivery(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.base = Path(temp.name).resolve()
        self.target = self.base / 'target'
        self.release = self.target / 'release'
        self.guard = self.release / 'hc-guard'
        self.play = self.release / 'hc-play'
        self.game = self.release / 'examples/hc_game'
        self.game.parent.mkdir(parents=True)
        self.libs = {k: b'MTLB-' + k.encode() + b'!' for k in (*delivery.PROGRAMS, 'authored')}
        self.guard.write_bytes(MACH + b''.join(self.libs.values()))
        self.play.write_bytes(MACH + b''.join(self.libs[k] for k in delivery.PROGRAMS))
        self.game.write_bytes(MACH + b'game')
        self.flags = {'CARGO_TARGET_DIR': str(self.target)}
        self.files = {'hc-guard': self.play.read_bytes(), 'hc-game': self.game.read_bytes(),
                      'world.hcu': WORLD, 'LICENSE': (suite.ROOT / 'LICENSE').read_bytes(),
                      'README.md': (delivery.SOURCE / 'README.md').read_bytes()}

    def inspect(self):
        with patch('delivery.modules', return_value=self.libs):
            return delivery.inspect(self.release, self.guard, self.play, self.game)

    def fill(self, destination):
        for root in destination.roots:
            for name in ('A', 'B'):
                path = root / name
                path.mkdir(mode=0o700)
                for file, data in self.files.items():
                    (path / file).write_bytes(data)
                    (path / file).chmod(0o700 if file.startswith('hc-') else 0o600)
        return destination.roots[-1] / 'B'

    def test_given_authoring_library_when_embedded_in_play_then_reject(self):
        self.play.write_bytes(self.play.read_bytes() + self.libs['authored'])
        self.assertRaises(ValueError, self.inspect)

    def test_given_restricted_programs_when_sealing_then_bind_play_and_server(self):
        expected = self.inspect()
        self.assertIn('delivery play ' + delivery.sha(self.play.read_bytes()), expected)
        self.assertIn('delivery server ' + delivery.sha(self.game.read_bytes()), expected)

    def test_given_plain_installations_when_sealed_then_keep_final_copies_outside_checkout(self):
        with delivery.storage(CASE, 'plain', self.flags) as destination:
            self.fill(destination)
            self.assertEqual(len(delivery.seal(destination)), 15)
            self.assertEqual(Path(self.flags['HC_DELIVERY']), self.base / 'delivery/EXE-02')
        self.assertEqual((destination.roots[-1] / 'A/world.hcu').read_bytes(), WORLD)
        self.assertFalse(destination.roots[0].exists())

    def test_given_an_alias_when_sealing_then_refuse_linked_components(self):
        with delivery.storage(CASE, 'balance', self.flags) as destination:
            path = self.fill(destination) / 'world.hcu'
            path.unlink()
            os.link(path.parent.parent / 'A/world.hcu', path)
            self.assertRaises(ValueError, delivery.seal, destination)

    def test_given_disjoint_widths_when_both_copies_are_changed_then_refuse(self):
        with delivery.storage(CASE, 'instrumented', self.flags) as destination:
            self.fill(destination)
            for copy in ('A', 'B'):
                (destination.roots[1] / copy / 'world.hcu').write_bytes(WORLD + b'x')
            self.assertRaises(ValueError, delivery.seal, destination)

    def test_given_an_extra_payload_when_transferring_then_reject(self):
        with delivery.storage(CASE, 'margins', self.flags) as destination:
            (self.fill(destination) / 'unsafe').write_text('builder')
            self.assertRaises(ValueError, delivery.seal, destination)

    def test_given_delivery_is_checkout_when_allocating_then_refuse(self):
        with patch('delivery.ROOT', self.base / 'delivery'):
            self.assertRaises(ValueError, delivery.retained, self.flags, CASE)

    def test_given_illegal_name_when_allocating_then_refuse(self):
        self.assertRaises(ValueError, delivery.storage(CASE, '../plain', self.flags).__enter__)

    def logs(self):
        sealed = {}
        entries = {}
        for kind in ('plain', 'balance', 'margins'):
            with delivery.storage(CASE, kind, self.flags) as destination:
                self.fill(destination)
                sealed[kind] = delivery.seal(destination)
                entries[kind] = self.inspect()
            if kind == 'plain':
                sealed['instrumented'] = [s.replace('plain', 'instrumented') for s in sealed[kind]]
            else:
                self.game.write_bytes(self.game.read_bytes() + b'measure')
                self.files['hc-game'] = self.game.read_bytes()
            self.guard.write_bytes(self.guard.read_bytes() + b'measure')
            self.play.write_bytes(self.play.read_bytes() + b'measure')
            self.files['hc-guard'] = self.play.read_bytes()
        creator = {k: v[0].split()[-1] for k, v in entries.items()}
        probe = [f"worker {creator['plain']}", *entries['plain']]
        probe += sealed['plain'] + sealed['instrumented'] + sealed['balance']
        balance = [f"{creator['balance']} hc-guard", *entries['balance']]
        meter = [f"worker {creator['margins']}", *entries['margins']]
        return {'probe.log': '\n'.join(probe), 'probe/identities.txt': '\n'.join(balance),
                'meter/margins.identities': '\n'.join(meter),
                'meter/margins.log': '\n'.join(sealed['margins'])}

    def test_given_all_modes_when_reading_offline_then_verify_every_component(self):
        delivery.verify(self.logs(), CASE)

    def test_given_a_different_world_when_reading_margins_then_reject(self):
        logs = self.logs()
        logs['meter/margins.log'] = logs['meter/margins.log'].replace(delivery.sha(WORLD), 'c' * 64)
        self.assertRaises(ValueError, delivery.verify, logs, CASE)

    def test_given_an_extra_program_when_reading_balance_then_reject(self):
        logs = self.logs()
        logs['probe/identities.txt'] += '\ndelivery library authored ' + 'c' * 64
        self.assertRaises(ValueError, delivery.verify, logs, CASE)

    def test_given_a_missing_width_when_reading_plain_then_reject(self):
        logs = self.logs()
        logs['probe.log'] = logs['probe.log'].replace('package plain 64', 'package plain 128')
        self.assertRaises(ValueError, delivery.verify, logs, CASE)

    def test_given_a_mixed_game_binary_when_reading_offline_then_reject(self):
        logs = self.logs()
        logs['probe.log'] = logs['probe.log'].replace('hc-game 700', 'hc-guard 700', 1)
        self.assertRaises(ValueError, delivery.verify, logs, CASE)
