"""Host-only qualification checks for the installed game processes."""
from contextlib import nullcontext
from dataclasses import replace
from io import StringIO
from pathlib import Path
import json
import shutil
import sys
import tempfile
import unittest
from unittest.mock import Mock, patch

import margins
import probe
import record
import suite
from test_suite import manifest


CASE = suite.Plan('package', 'EXE-02', 'check_package', ((4, 1, 64),), b'ok\n')
FULL = Path('/test/release/hc-guard')
CLIENT = FULL.parent / 'examples/check_package'
PLAY = FULL.with_name('hc-play')
GAME = CLIENT.with_name('hc_game')
COMMAND = (CLIENT, FULL, PLAY, GAME)


class Installed(unittest.TestCase):
    def test_given_a_packaged_plan_when_invoked_then_use_the_installed_pair_and_the_author_guard(self):
        self.assertTrue(CASE.packaged)
        self.assertEqual(CASE.program, 'session')
        self.assertEqual(suite.invocation(CASE, CLIENT, FULL), COMMAND)
        with self.assertRaises(ValueError):
            _ = replace(CASE, task='CAL-02').packaged
        with self.assertRaises(ValueError):
            _ = replace(CASE, example='check_calibration').packaged

    def test_given_an_older_profile_when_invoked_then_leave_its_arity_unchanged(self):
        self.assertFalse(suite.plan('world').packaged)
        self.assertEqual(suite.invocation(suite.plan('world'), CLIENT, FULL), (CLIENT, FULL))
        result = suite.invocation(suite.plan('interrupted'), CLIENT, FULL)
        self.assertEqual(result, (CLIENT, FULL, 'pickup'))

    def test_given_a_swapped_worker_or_foreign_server_when_launching_then_reject_before_spawn(self):
        with patch('margins.subprocess.Popen') as spawn:
            for args in ((CLIENT, PLAY, FULL, GAME), (CLIENT, FULL, PLAY, CLIENT),
                         (CLIENT, FULL, PLAY, Path('/other/hc_game')), ('x', 'g', 'p', 's')):
                self.assertRaises(ValueError, margins.run_command, args, {}, None, None)
            spawn.assert_not_called()

    def test_given_a_transfer_when_measuring_then_retain_process_group_and_deadline(self):
        with patch('margins.subprocess.Popen') as spawn:
            child = spawn.return_value.__enter__.return_value
            child.wait.return_value = 0
            self.assertEqual(margins.run_command(COMMAND, {}, None, None), 0)
            self.assertTrue(spawn.call_args.kwargs['start_new_session'])
            child.wait.assert_called_once_with(timeout=450)

    def test_given_an_altered_program_when_checking_the_package_then_validate_the_manifest_first(self):
        data = manifest()
        data['kernels']['bulletins']['entry'] = 'hc_history_v1'
        logs = {'probe/manifest.json': json.dumps(data)}
        with self.assertRaisesRegex(ValueError, 'bulletins'):
            record.libraries(logs, CASE)

    def test_given_an_installed_package_when_sealing_then_include_both_workers_and_the_server(self):
        with patch('suite.subprocess.check_output', return_value=b'same'), \
             patch('suite.Path.read_bytes', return_value=b'same'):
            files = suite.sources('package')
        for path in ('hc-play.rs', 'hc_game.rs', 'check_package.rs', 'metal/play.rs',
                     'metal/worker.rs', 'metal/supervisor.rs', 'metal/delivery.py',
                     'metal/balance_pair.py', 'metal/bridge.py', 'metal/history_bridge.py',
                     'check_package/LICENSE', 'check_package/README.md', 'check_package/installation.rs'):
            self.assertIn('/' + path + '\n', files)
        self.assertIn('  LICENSE\n', files)
        self.assertEqual(len(files.splitlines()), len(set(files.splitlines())))

    def test_given_one_measured_command_when_finishing_then_seal_only_after_success(self):
        delivery = Mock()
        delivery.storage.return_value = nullcontext(Path('/copy'))
        delivery.seal.return_value = ['package margins closed']
        stream = StringIO()
        with patch.dict(sys.modules, delivery=delivery), patch('margins.run_command') as run:
            run.return_value = 1
            self.assertEqual(margins.run_mode(CASE, 'margins', COMMAND, {}, (None, None, stream)), 1)
            delivery.seal.assert_not_called()
            run.return_value = 0
            self.assertEqual(margins.run_mode(CASE, 'margins', COMMAND, {}, (None, None, stream)), 0)
        self.assertEqual(stream.getvalue(), 'package margins closed\n')
        delivery.seal.assert_called_once_with(Path('/copy'))

    def test_given_a_metered_build_when_linking_then_use_all_four_programs(self):
        with patch('margins.command') as command, patch('margins.await_admission'):
            margins.compile_pair(Path('/work'), CASE)
        self.assertEqual(command.call_count, 2)
        drivers, examples = [call.args for call in command.call_args_list]
        self.assertEqual(drivers[-4:], ('--bin', 'hc-guard', '--bin', 'hc-play'))
        self.assertEqual(examples[-4:], ('--example', 'check_package', '--example', 'hc_game'))

    def test_given_a_measured_worker_when_instrumenting_then_capture_each_command_once(self):
        import balance_pair
        with tempfile.TemporaryDirectory() as d:
            source = suite.ROOT / 'crates/driver/src/device/metal/play.rs'
            path = Path(d) / 'play.rs'
            path.write_bytes(source.read_bytes())
            balance_pair.instrument(path)
            changed = path.read_text()
            self.assertEqual(changed.count('super::balance::start(cmd);'), 1)
            self.assertEqual(changed.count('super::balance::finish(false)?;'), 1)
            self.assertRaises(ValueError, balance_pair.instrument, path)

    def test_given_a_qualified_plan_when_selecting_targets_then_only_the_new_profile_expands(self):
        with patch('suite.revision', return_value='ids'), patch('suite.sources', return_value=''):
            with tempfile.TemporaryDirectory() as path, patch('sys.stdout', new_callable=StringIO) as log:
                suite.main('package', path, 'base')
                self.assertEqual(log.getvalue(), 'check_package package\n')
            with tempfile.TemporaryDirectory() as path, patch('sys.stdout', new_callable=StringIO) as log:
                suite.main('world', path, 'base')
                self.assertEqual(log.getvalue(), 'check_world\n')

    def test_given_a_missing_release_target_when_checking_the_trial_then_refuse(self):
        logs = {'ids': 'ids\n', 'sources': 'sources\n', 'probe.log': CASE.summary() + '\n'}
        trial = logs['ids'] + logs['sources']
        trial += 'release-consumer cargo build --frozen --release -p hermeneutic-core --example hc_game --example check_package\n'
        trial += 'release-guard cargo build --frozen --release -p hermeneutic-driver --bin hc-guard --bin hc-play\n'
        trial += ''.join(name + '=ok\n' for name in record.STAGES) + record.seal(logs) + 'complete=ok\n'
        record.check_trial(logs, CASE, trial)
        for token in ('--example hc_game ', ' --bin hc-play', '--release ', 'release-guard '):
            self.assertRaises(ValueError, record.check_trial, logs, CASE, trial.replace(token, ''))

    def test_given_an_incomplete_inventory_when_sealing_the_trial_then_refuse(self):
        logs = {'probe/manifest.json': json.dumps(manifest())}
        delivery = Mock()
        delivery.verify.side_effect = ValueError('bad delivery')
        with patch('record.plan', return_value=CASE), patch('record.verify'), \
             patch('record.capture', return_value=logs), patch.dict(sys.modules, delivery=delivery), \
             patch('sys.stdout', new_callable=StringIO) as log:
            with self.assertRaisesRegex(ValueError, 'bad delivery'):
                record.main('package', '/frozen', '--seal')
            self.assertFalse(log.getvalue())
        delivery.verify.assert_called_once_with(logs, CASE)

    def test_given_a_release_probe_when_measuring_then_do_not_reuse_delivery_or_shader_flags(self):
        def complete(command, flags, data, log):
            self.assertEqual(command, COMMAND)
            self.assertNotIn('HC_DELIVERY', flags)
            self.assertEqual(flags['MTL_SHADER_VALIDATION'], '0')
            data.write(CASE.expected)
            log.write(b'Metal device=Apple M1 job=4 rows=1 width=64\n')
            return 0

        delivery = Mock()
        delivery.storage.return_value = nullcontext(Path('/fresh'))
        delivery.seal.return_value = ['package plain closed']
        env = {'HC_DELIVERY': 'old', 'MTL_SHADER_VALIDATION': '1'}
        with patch('probe.await_admission'), patch('probe.balance.admit'), \
             patch.dict('os.environ', env), patch.dict(sys.modules, delivery=delivery), \
             patch('margins.run_command', side_effect=complete), patch('sys.stdout', new_callable=StringIO) as log:
            with tempfile.TemporaryDirectory() as d:
                probe.run(Path(d), 'plain', CLIENT, FULL, CASE)
            self.assertIn('package plain closed\nplain exit 0 total_us ', log.getvalue())
        delivery.seal.assert_called_once_with(Path('/fresh'))

    def test_given_a_meter_copy_when_intercepting_then_capture_worker_and_parent(self):
        with tempfile.TemporaryDirectory() as d, patch('margins.copy_sources'):
            root = Path(d)
            relative = 'crates/driver/src/device/metal'
            metal = root / relative
            shutil.copytree(suite.ROOT / relative, metal)
            margins.isolate(root)
            self.assertIn('bytes.starts_with(&14u32', (metal / 'supervisor.rs').read_text())
            self.assertIn('meter.finish(&device)?;', (metal / 'runtime.rs').read_text())
            self.assertIn('worker::run_page(', (metal / 'play.rs').read_text())
            self.assertIn('worker::run_history(', (metal / 'play.rs').read_text())

    def test_given_a_balance_copy_when_intercepting_then_capture_both_workers(self):
        import balance_bind
        import balance_pair
        with tempfile.TemporaryDirectory() as d, patch('balance_bind.copy_sources'):
            root = Path(d)
            metal = root / balance_bind.BASE
            sources = Path('kernels/metal/diagnostics')
            shutil.copytree(suite.ROOT / balance_bind.BASE, metal)
            (root / sources).mkdir(parents=True)
            for name in ('balance_book.rs', 'balance_hook.rs'):
                shutil.copy(suite.ROOT / sources / name, root / sources)
            balance_bind.isolate(root)
            balance_pair.instrument(metal / 'play.rs')
            for name in ('play.rs', 'worker.rs'):
                self.assertEqual((metal / name).read_text().count('super::balance::start(cmd);'), 1)
                self.assertEqual((metal / name).read_text().count('super::balance::finish(false)?;'), 1)

    def test_given_an_aliased_macos_tmp_when_building_balance_then_use_canonical_paths(self):
        with tempfile.TemporaryDirectory() as d:
            base = Path(d).resolve()
            folder = base / 'review'
            folder.mkdir()
            temp = base / 'private'
            temp.mkdir()
            alias = base / 'tmp'
            alias.symlink_to(temp, target_is_directory=True)
            delivery = Mock()
            delivery.inspect.return_value = []
            with patch('sys.platform', 'darwin'), patch('sys.argv', ['probe', 'package', str(folder)]), \
                 patch('probe.verify'), patch('probe.await_admission'), patch('probe.identities'), \
                 patch('probe.month_manifest'), patch('probe.run'), patch('probe.balance.build') as build, \
                 patch('pathlib.Path.read_bytes', return_value=b'{}'), patch('sys.stdout', new_callable=StringIO), \
                 patch('tempfile.TemporaryDirectory', return_value=nullcontext(str(alias))), \
                 patch.dict(sys.modules, delivery=delivery), patch('balance_pair.build') as pair:
                probe.main()
            self.assertEqual(build.call_args.args[0], temp)
            self.assertEqual(pair.call_args.args[0], temp)
