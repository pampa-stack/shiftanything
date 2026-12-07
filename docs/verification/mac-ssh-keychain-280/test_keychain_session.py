import importlib.util
from pathlib import Path
import tempfile
import os
import subprocess
import sys
import unittest
from unittest.mock import patch
from types import SimpleNamespace

spec = importlib.util.spec_from_file_location('keychain_session', Path(__file__).with_name('keychain-session.py'))
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class KeychainSessionTests(unittest.TestCase):
    def test_outside_domain_changes_include_existing_and_byhost_without_reading_contents(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            (root / 'ByHost').mkdir()
            existing = root / 'org.example.existing.plist'
            existing.write_bytes(b'old')
            guard = module.PreferenceGuard(root)
            old_time = existing.stat().st_mtime_ns
            existing.write_bytes(b'new')
            os.utime(existing, ns=(old_time, old_time))
            new = root / 'ByHost/org.example.new.synthetic.plist'
            new.touch()
            with patch.object(Path, 'read_bytes', side_effect=AssertionError('must not read preferences')):
                with self.assertRaises(RuntimeError) as error:
                    guard.check()
            self.assertIn(str(existing), str(error.exception))
            self.assertIn(str(new), str(error.exception))

    def test_outside_write_stops_the_running_proof_and_preserves_the_residue(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            prefs = root / 'personal-preferences'
            prefs.mkdir()
            home = root / 'profile'
            home.mkdir()
            residue = prefs / 'org.example.escape.plist'
            later = home / 'should-not-run'
            guard = module.PreferenceGuard(prefs)
            code = 'from pathlib import Path; import sys,time; Path(sys.argv[1]).touch(); time.sleep(60); Path(sys.argv[2]).touch()'
            with self.assertRaisesRegex(RuntimeError, 'STOP: preference domains outside profile'):
                guard.run([sys.executable, '-c', code, str(residue), str(later)], dict(os.environ), 5, home)
            self.assertTrue(residue.is_file())
            self.assertFalse(later.exists())

    def test_private_preferences_do_not_trip_the_guard_and_child_failure_stays_failure(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            prefs = root / 'personal-preferences'
            prefs.mkdir()
            home = root / 'profile'
            home.mkdir()
            private = home / 'private.plist'
            code = 'from pathlib import Path; import sys; Path(sys.argv[1]).touch(); sys.exit(7)'
            outcome = module.PreferenceGuard(prefs).run([sys.executable, '-c', code, str(private)], dict(os.environ), 5, home)
            self.assertEqual(outcome.returncode, 7)
            self.assertTrue(private.exists())

    def test_unreadable_or_symlinked_preferences_stop_before_starting_a_child(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            alias = root / 'ByHost'
            alias.symlink_to(root, target_is_directory=True)
            with self.assertRaises(RuntimeError):
                module.PreferenceGuard(root)
            alias.unlink()
            guard = module.PreferenceGuard(root)
            with patch.object(module, 'preference_domain_snapshot', side_effect=PermissionError('synthetic')), patch.object(module.subprocess, 'Popen') as child:
                with self.assertRaises(RuntimeError):
                    guard.run(['/child'], {}, 5, root)
                child.assert_not_called()

    def test_longer_budget_keeps_the_command_and_its_arguments(self):
        argv = ['/proof', '--', '/child', '--timeout', 'a-command-argument']
        home, command, default = module.command_options(argv)
        changed_home, changed_command, longer = module.command_options(['/proof', '--timeout', '900', *argv[1:]])
        self.assertEqual(changed_home, home)
        self.assertEqual(changed_command, command)
        self.assertGreater(longer, default)
        self.assertIn('a-command-argument', changed_command)

    def test_invalid_budget_stops_before_reading_or_writing_keychains(self):
        for value in ['0', '-1', '1801', 'forever', 'inf']:
            with self.subTest(value=value), patch.object(module, 'private_environment') as environment, patch.object(module, 'configure') as configure:
                with self.assertRaisesRegex(ValueError, 'command timeout'):
                    module.main(['/proof', '--timeout', value, '--', '/child'])
                environment.assert_not_called()
                configure.assert_not_called()

    def test_budget_accepts_both_boundaries_without_consuming_command_arguments(self):
        for boundary in (1, 1800):
            with self.subTest(boundary=boundary):
                home, command, timeout = module.command_options(['/proof', '--timeout', str(boundary), '--', '/child', '--timeout', 'child-value'])
                self.assertEqual(home, Path('/proof'))
                self.assertEqual(command, ['/child', '--timeout', 'child-value'])
                self.assertEqual(timeout, boundary)

    def test_refuses_unmarked_or_symlinked_profile(self):
        with tempfile.TemporaryDirectory() as folder:
            home = Path(folder).resolve()
            with self.assertRaises(ValueError):
                module.private_environment(home)
            (home / '.shift280-profile').touch()
            alias = home / 'alias'
            alias.symlink_to(home, target_is_directory=True)
            with self.assertRaises(ValueError):
                module.private_environment(alias)

    def test_password_is_only_in_stdin_not_arguments_or_environment(self):
        with tempfile.TemporaryDirectory() as folder:
            home = Path(folder).resolve()
            (home / '.shift280-profile').touch()
            env = module.private_environment(home)
            chain = home / 'Library/Keychains/shift-test.keychain-db'
            inputs = []
            def run(args, **kwargs):
                self.assertEqual(args[0], '/usr/bin/security')
                self.assertNotIn('synthetic-password', str(args) + str(kwargs['env']))
                if 'input' in kwargs: inputs.append(kwargs['input'])
                chain.touch()
                return SimpleNamespace(returncode=0, stdout="", stderr="")
            prefs = (f'"{chain}"'.encode(), f'"{chain}"'.encode())
            with patch.object(module.secrets, 'token_hex', return_value='synthetic-password'), patch.object(module.subprocess, 'run', side_effect=run), patch.object(module, 'preferences', return_value=prefs):
                self.assertEqual(module.configure(home, env)[0], chain)
            self.assertEqual(len(inputs), 2)
            self.assertIn('unlock-keychain -p synthetic-password', inputs[1])

    def test_refuses_reuse_of_existing_keychain(self):
        with tempfile.TemporaryDirectory() as folder:
            home = Path(folder).resolve()
            chain = home / 'Library/Keychains/shift-test.keychain-db'
            chain.parent.mkdir(parents=True)
            chain.touch()
            with patch.object(module.subprocess, 'run') as run:
                with self.assertRaises(ValueError):
                    module.configure(home, {})
                run.assert_not_called()

    def test_wrong_private_search_list_stops_before_success(self):
        with tempfile.TemporaryDirectory() as folder:
            home = Path(folder).resolve()
            chain = home / 'Library/Keychains/shift-test.keychain-db'
            def run(*args, **kwargs):
                chain.touch()
                return SimpleNamespace(returncode=0, stdout="", stderr="")
            with patch.object(module.subprocess, 'run', side_effect=run), patch.object(module, 'preferences', return_value=(b'"/personal/login"', b'"/personal/login"')):
                with self.assertRaisesRegex(RuntimeError, 'default/search'):
                    module.configure(home, {})

    def test_interactive_error_never_exposes_password(self):
        with tempfile.TemporaryDirectory() as folder:
            home = Path(folder).resolve()
            result = SimpleNamespace(returncode=1, stdout="synthetic-password", stderr="Usage: rejected")
            with patch.object(module.secrets, 'token_hex', return_value='synthetic-password'), patch.object(module.subprocess, 'run', return_value=result):
                with self.assertRaises(RuntimeError) as error:
                    module.configure(home, {})
            self.assertNotIn('synthetic-password', str(error.exception))
            self.assertIn('<redacted>', str(error.exception))

    def test_failed_independent_probe_prevents_child_launch(self):
        with tempfile.TemporaryDirectory() as folder:
            home = Path(folder).resolve()
            (home / '.shift280-profile').touch()
            prefs = (b'"/personal/login"', b'"/personal/login"')
            failed = SimpleNamespace(returncode=1, stdout="FAIL locked")
            with patch.object(module, 'preferences', return_value=prefs), patch.object(module, 'configure', return_value=(home / 'private-chain', 'synthetic-password')), patch.object(module.subprocess, 'run', return_value=failed) as run, patch.object(module, 'gui_unlock') as broker:
                with self.assertRaisesRegex(RuntimeError, 'Security.framework'):
                    module.main([str(home), '--', '/child-must-not-run'])
                self.assertEqual(run.call_count, 1)
                broker.assert_not_called()

    def test_personal_change_restores_both_values_before_stopping(self):
        with tempfile.TemporaryDirectory() as folder:
            home = Path(folder).resolve()
            (home / '.shift280-profile').touch()
            before = (b'"/personal/default"', b'"/personal/login" "/Library/Keychains/System.keychain"')
            changed = (b'"/proof/private"', b'"/proof/private"')
            with patch.object(module, 'preferences', side_effect=[before, changed, changed, before]), patch.object(module, 'configure', return_value=(home / 'private-chain', 'synthetic-password')), patch.object(module.subprocess, 'run') as run, patch.object(module, 'gui_unlock') as broker:
                with self.assertRaisesRegex(RuntimeError, 'were restored'):
                    module.main([str(home), '--', '/child-must-not-run'])
                self.assertEqual([call.args[0] for call in run.call_args_list], [
                    ['/usr/bin/security', 'default-keychain', '-d', 'user', '-s', '/personal/default'],
                    ['/usr/bin/security', 'list-keychains', '-d', 'user', '-s', '/personal/login', '/Library/Keychains/System.keychain']])
                broker.assert_not_called()

    def test_unrestorable_baseline_prevents_any_keychain_write(self):
        with tempfile.TemporaryDirectory() as folder:
            home = Path(folder).resolve()
            (home / '.shift280-profile').touch()
            with patch.object(module, 'preferences', return_value=(b'', b'')), patch.object(module, 'configure') as configure:
                with self.assertRaisesRegex(RuntimeError, 'safely restored'):
                    module.main([str(home), '--', '/child-must-not-run'])
                configure.assert_not_called()

    def test_restoration_is_checked_and_failure_stays_a_failure(self):
        before = (b'"/personal/login"', b'"/personal/login"')
        with patch.object(module.subprocess, 'run') as run, patch.object(module, 'preferences', return_value=(b'"/proof/private"', b'"/proof/private"')):
            with self.assertRaisesRegex(RuntimeError, 'restoring personal'):
                module.restore_preferences({}, before)
            self.assertEqual(run.call_count, 2)


if __name__ == '__main__':
    unittest.main()
