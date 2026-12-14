import errno
import importlib.util
import io
from pathlib import Path
import tempfile
import os
import plistlib
import subprocess
import sys
import unittest
from unittest.mock import patch
from types import SimpleNamespace

spec = importlib.util.spec_from_file_location('keychain_session', Path(__file__).with_name('keychain-session.py'))
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class KeychainSessionTests(unittest.TestCase):
    def test_direct_cli_does_not_cache_proof_modules(self):
        helper = Path(__file__).with_name('keychain-session.py').resolve()
        with tempfile.TemporaryDirectory() as temporary:
            cache = Path(temporary)
            env = dict(os.environ)
            env.pop('PYTHONDONTWRITEBYTECODE', None)
            result = subprocess.run(
                [sys.executable, '-X', f'pycache_prefix={cache}', str(helper)],
                env=env, capture_output=True, text=True, timeout=30)
            self.assertEqual(result.returncode, 1, result.stderr)
            self.assertIn('usage: keychain-session.py', result.stderr)
            helper_cache = cache.joinpath(*helper.parent.parts[1:])
            self.assertEqual(list(helper_cache.glob('*.pyc')), [])

    def setUp(self):
        labels = patch.object(module, 'loaded_launchd_labels', return_value=frozenset())
        labels.start()
        self.addCleanup(labels.stop)

    def test_identity_collector_keeps_bundle_names_helpers_team_and_signer(self):
        with tempfile.TemporaryDirectory() as temporary:
            home = Path(temporary)
            bundle = home / 'Applications/Own.app'
            child = bundle / 'Contents/Helpers/Child.app'
            for app, domain in [(bundle, 'org.own.application'), (child, 'org.own.helper')]:
                (app / 'Contents').mkdir(parents=True)
                (app / 'Contents/Info.plist').write_bytes(plistlib.dumps({
                    'CFBundleIdentifier': domain, 'CFBundleName': 'Own Name', 'CFBundleExecutable': 'OwnExe'}))
            result = SimpleNamespace(returncode=0, stdout='', stderr='TeamIdentifier=OWNTEAM42\nAuthority=Developer ID Application: Own Publisher (OWNTEAM42)\n')
            cache = {}
            with patch.object(module.subprocess, 'run', return_value=result) as command:
                identities = module.profile_app_identifiers(home, cache)
                self.assertTrue({'org.own.application', 'org.own.helper', 'Own Name', 'OwnExe', 'OWNTEAM42', 'Own Publisher'} <= identities)
                calls = command.call_count
                self.assertEqual(identities, module.profile_app_identifiers(home, cache))
                self.assertEqual(command.call_count, calls)
                self.assertTrue(all(call.args[0][:3] == ['/usr/bin/codesign', '-dv', '--verbose=4'] for call in command.call_args_list))

    def test_labplot_excludes_shared_python_framework_but_keeps_own_domain_helper(self):
        with tempfile.TemporaryDirectory() as temporary:
            home = Path(temporary); main = home / 'Applications/LabPlot.app'
            fixtures = [
                (main, 'org.kde.labplot', 'LabPlot'),
                (main / 'Contents/Helpers/Own.app', 'org.kde.labplot.helper', 'OwnHelper'),
                (main / 'Contents/Frameworks/Python.app', 'org.python.python', 'Python'),
                (main / 'Contents/Helpers/Qt.app', 'org.qt-project.QtWebEngineProcess', 'QtWebEngineProcess'),
                (main / 'Contents/Helpers/Sparkle.app', 'com.sparkle-project.Updater', 'SparkleUpdater'),
                (main / 'Contents/Helpers/Lookalike.app', 'org.kdeevil.helper', 'Lookalike')]
            for app, domain, name in fixtures:
                (app / 'Contents').mkdir(parents=True, exist_ok=True)
                (app / 'Contents/Info.plist').write_bytes(plistlib.dumps({
                    'CFBundleIdentifier': domain, 'CFBundleName': name, 'CFBundleExecutable': name}))
            signed = SimpleNamespace(returncode=0, stdout='', stderr='TeamIdentifier=OWNTEAM42\nAuthority=Developer ID Application: Own Publisher (OWNTEAM42)\n')
            with patch.object(module.subprocess, 'run', return_value=signed) as command, patch('sys.stdout', io.StringIO()) as output:
                identities = module.profile_app_identifiers(home, {})
            self.assertTrue({'org.kde.labplot', 'LabPlot', 'org.kde.labplot.helper', 'OwnHelper', 'OWNTEAM42', 'Own Publisher'} <= identities)
            for _, domain, name in fixtures[2:]:
                self.assertNotIn(domain, identities); self.assertNotIn(name, identities)
                self.assertIn(domain, output.getvalue()); self.assertIn('third-party domain', output.getvalue())
            self.assertEqual({call.args[0][-1] for call in command.call_args_list}, {str(main), str(fixtures[1][0])})

    def test_preexisting_other_application_requires_continuous_process(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        prefs = Path(temporary.name) / 'Preferences'; prefs.mkdir()
        path = prefs / 'org.own.synthetic.plist'; path.write_bytes(b'own old')
        make_guard = lambda: module.PreferenceGuard(prefs)
        label = 'application.org.own.synthetic.1.2'
        record = ('42', '/own/Synthetic.app/Contents/MacOS/Own', 'own start', label)
        apps = {'org.own.synthetic': (record,)}
        with patch.object(module, 'loaded_launchd_labels', return_value={label}), patch.object(module, 'running_launchd_apps', return_value=apps) as running:
            guard = make_guard()
            path.write_bytes(b'own changed')
            with patch('sys.stdout', io.StringIO()) as output:
                guard.check()
            self.assertIn('pid=42', output.getvalue())
            self.assertEqual(path.read_bytes(), b'own changed')
            running.return_value = {}
            path.write_bytes(b'own changed again')
            with self.assertRaises(RuntimeError): guard.check()
            self.assertEqual(path.read_bytes(), b'own changed again')

    def test_loaded_other_agent_notice_does_not_exempt_the_tested_app(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            path = root / 'us.synthetic.updater.plist'
            path.touch()
            with patch.object(module, 'loaded_launchd_labels', return_value={'us.synthetic.updater'}):
                guard = module.PreferenceGuard(root)
                path.write_bytes(b'own fixture changed')
                with patch('sys.stdout', io.StringIO()) as output:
                    guard.check()
                self.assertIn('label=us.synthetic.updater', output.getvalue())
                with patch.object(module, 'profile_app_domains', return_value={'us.synthetic'}):
                    guard.check()
                path.write_bytes(b'own fixture changed again')
                with self.assertRaises(RuntimeError): guard.check()
                self.assertEqual(path.read_bytes(), b'own fixture changed again')

    def test_new_external_plist_makes_the_cli_fail_even_when_child_exits_successfully(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            prefs = root / 'personal-preferences'
            prefs.mkdir()
            home = root / 'profile'
            home.mkdir()
            residue = prefs / 'org.example.new-domain.plist'
            guard = module.PreferenceGuard(prefs)
            command = [sys.executable, '-c', 'from pathlib import Path; import sys; Path(sys.argv[1]).touch()', str(residue)]
            def proof(_argv):
                return guard.run(command, dict(os.environ), 5, home).returncode
            diagnostic = io.StringIO()
            with patch.object(module, 'main', side_effect=proof), patch.object(sys, 'stderr', diagnostic):
                status = module.cli([])
            self.assertNotEqual(status, 0)
            self.assertIn('FAIL STOP:', diagnostic.getvalue())
            self.assertIn(str(residue), diagnostic.getvalue())
            self.assertTrue(residue.is_file())

    def test_known_unprefixed_system_agent_is_notice_but_new_agent_still_stops(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            known = root / 'ContextStoreAgent.plist'
            known.touch()
            guard = module.PreferenceGuard(root)
            known.write_bytes(b'synthetic change')
            guard.check()
            new = root / 'loginwindow.plist'
            new.touch()
            with self.assertRaisesRegex(RuntimeError, 'loginwindow.plist'):
                guard.check()

    def test_app_system_identity_stays_protected_after_bundle_is_removed(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            owned = root / 'pbs.plist'
            owned.touch()
            guard = module.PreferenceGuard(root)
            with patch.object(module, 'profile_app_domains', return_value={'pbs'}):
                guard.check()
            owned.write_bytes(b'changed after uninstall')
            with self.assertRaisesRegex(RuntimeError, 'pbs.plist'):
                guard.check()

    def test_existing_apple_system_change_is_recorded_without_reading_values(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            system = root / 'com.apple.xpc.activity2.plist'
            system.write_bytes(b'old')
            guard = module.PreferenceGuard(root)
            system.write_bytes(b'changed')
            with patch.object(Path, 'read_bytes', side_effect=AssertionError('no personal values')), patch('builtins.print') as receipt:
                guard.check()
                guard.check()
            self.assertEqual(len(receipt.call_args_list), 1)
            self.assertIn(str(system), str(receipt.call_args))
            self.assertNotIn('changed', str(receipt.call_args))

    def test_new_apple_plist_still_stops_after_an_existing_one_was_recorded(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            system = root / 'com.apple.xpc.activity2.plist'
            system.touch()
            guard = module.PreferenceGuard(root)
            system.write_bytes(b'updated')
            with patch('builtins.print'):
                guard.check()
            new = root / 'com.apple.new-domain.plist'
            new.touch()
            with self.assertRaises(RuntimeError) as error:
                guard.check()
            self.assertIn(str(new), str(error.exception))

    def test_app_and_login_helper_domains_stop_even_with_an_apple_prefix(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            prefs = root / 'preferences'
            (prefs / 'ByHost').mkdir(parents=True)
            home = root / 'private-profile'
            app = home / 'Applications/Synthetic.app/Contents'
            helper = app / 'Library/LoginItems/Helper.app/Contents'
            helper.mkdir(parents=True)
            for bundle, domain in [(app, 'com.apple.synthetic'), (helper, 'com.apple.separate-helper')]:
                (bundle / 'Info.plist').write_bytes(plistlib.dumps({'CFBundleIdentifier': domain}))
            existing = prefs / 'com.apple.synthetic.plist'
            nested = prefs / 'ByHost/com.apple.separate-helper.host-id.plist'
            existing.touch()
            nested.touch()
            guard = module.PreferenceGuard(prefs, home)
            existing.write_bytes(b'main')
            nested.write_bytes(b'helper')
            with self.assertRaises(RuntimeError) as error:
                guard.check()
            self.assertIn(str(existing), str(error.exception))
            self.assertIn(str(nested), str(error.exception))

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

    def test_preferences_only_proof_retries_eintr_without_scanning_containers(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder).resolve()
            home = root / 'profile'
            home.mkdir()
            (home / '.shift280-profile').touch()
            login = root / 'login'
            preferences = login / 'Library/Preferences'
            byhost = preferences / 'ByHost'
            byhost.mkdir(parents=True)
            (login / 'Library/Containers').mkdir()
            private_apps = home / 'Applications'
            private_apps.mkdir()
            searched = []
            scan = os.scandir

            def interrupt_once(path):
                path = Path(path)
                self.assertIn(path, (preferences, byhost, private_apps))
                searched.append(path)
                if path == byhost and searched.count(byhost) == 1:
                    raise InterruptedError(errno.EINTR, 'synthetic interruption')
                return scan(path)

            prefs = (b'"/synthetic/login"', b'"/synthetic/login"')
            probe = subprocess.CompletedProcess([], 0, stdout='PASS own probe')
            with (patch.object(module.pwd, 'getpwuid', return_value=SimpleNamespace(pw_dir=login)),
                  patch.object(module.os, 'scandir', side_effect=interrupt_once),
                  patch.object(module, 'preferences', return_value=prefs),
                  patch.object(module, 'configure', return_value=(home / 'private', 'synthetic')),
                  patch.object(module.subprocess, 'run', return_value=probe),
                  patch.object(module, 'gui_unlock'), patch.object(module, 'stop_profile_apps'),
                  patch.object(module, 'loaded_launchd_labels', side_effect=AssertionError('unscoped lookup')),
                  patch.object(module.PreferenceGuard, 'run', return_value=probe) as child):
                result = module.main([str(home), '--preferences-only', '--', '/own-child'])
                self.assertEqual(result, 0)
                self.assertTrue(any(call.args[0] == ['/own-child'] for call in child.call_args_list))
            self.assertGreater(searched.count(byhost), 1)
            self.assertIn(private_apps, searched)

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
