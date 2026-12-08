"""Synthetic own fixtures only. No test touches a real login Library."""
import importlib.util
import io
import os
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location('new_entry_cleanup', Path(__file__).with_name('new_entry_cleanup.py'))
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class CleanupTests(unittest.TestCase):
    def setUp(self):
        labels = patch.object(module, 'loaded_launchd_labels', return_value=frozenset())
        labels.start()
        self.addCleanup(labels.stop)
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.login = self.root / 'login'
        self.prefs = self.login / 'Library/Preferences'
        self.prefs.mkdir(parents=True)
        self.home = self.root / 'private'
        self.home.mkdir()
        (self.home / '.shift280-profile').touch()

    def guard(self, domains=()):
        return module.NewEntryCleanup(self.login, self.home, lambda _home: set(domains))

    def test_preexisting_other_application_requires_continuous_process(self):
        path = self.prefs / 'org.own.synthetic.plist'
        path.write_bytes(b'own old')
        make_guard = self.guard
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

    def test_existing_other_app_storage_requires_the_same_baseline_process(self):
        domain = 'org.own.synthetic'
        label = 'application.' + domain + '.1.2'
        record = ('42', '/own/Synthetic.app/Contents/MacOS/Own', 'own start', label)
        apps = {domain: (record,)}
        paths = [self.login / 'Library/HTTPStorages' / (domain + '.binarycookies'),
                 self.login / 'Library/Caches' / domain]
        for path in paths: path.parent.mkdir(parents=True, exist_ok=True); path.write_bytes(b'own old')
        with patch.object(module, 'loaded_launchd_labels', return_value={label}), patch.object(module, 'running_launchd_apps', return_value=apps) as running:
            guard = self.guard()
            for path in paths: path.write_bytes(b'own changed')
            with patch.object(Path, 'open', side_effect=AssertionError('no personal values read')), patch('sys.stdout', io.StringIO()) as output:
                guard.check()
            self.assertIn('pid=42', output.getvalue())
            self.assertTrue(all(path.read_bytes() == b'own changed' for path in paths))
            running.return_value = {}
            for path in paths: path.write_bytes(b'own changed again')
            with self.assertRaises(RuntimeError): guard.check()
            self.assertFalse((self.home / '.outside-backup').exists())

    def test_app_storage_never_exempts_owned_restarted_new_deleted_or_other_paths(self):
        domain = 'org.own.synthetic'; label = 'application.' + domain + '.1.2'
        record = ('42', '/own/Synthetic.app/Contents/MacOS/Own', 'own start', label)
        apps = {domain: (record,)}
        for case in ['owned', 'restarted', 'new_process', 'deleted', 'other_root', 'cache_suffix', 'symlink']:
            with self.subTest(case=case), tempfile.TemporaryDirectory() as temporary:
                login = Path(temporary)/'login'; home = Path(temporary)/'private'; home.mkdir(); (home/'.shift280-profile').touch()
                folder = 'Application Support' if case == 'other_root' else ('Caches' if case == 'cache_suffix' else 'HTTPStorages')
                path = login/'Library'/folder/(domain+'.binarycookies'); path.parent.mkdir(parents=True); path.write_bytes(b'own old')
                with patch.object(module, 'loaded_launchd_labels', return_value={label}), patch.object(module, 'running_launchd_apps', return_value={} if case == 'new_process' else apps) as running:
                    guard = module.NewEntryCleanup(login, home, lambda _home: {domain} if case == 'owned' else set())
                    if case == 'restarted': running.return_value = {domain: ((record[0],record[1],'new start',label),)}
                    if case == 'new_process': running.return_value = apps
                    if case == 'deleted': path.unlink()
                    elif case == 'symlink':
                        target = login/'own-target'; target.write_bytes(b'own fixture'); path.unlink(); path.symlink_to(target)
                    else: path.write_bytes(b'own changed')
                    with self.assertRaises(RuntimeError): guard.check()

    def test_existing_cache_directory_is_notice_but_new_other_app_storage_is_not_cleaned(self):
        domain='org.own.synthetic'; label='application.'+domain+'.1.2'
        apps={domain:(('42','/own/Own.app/Contents/MacOS/Own','own start',label),)}
        cache=self.login/'Library/Caches'/domain; cache.mkdir(parents=True)
        with patch.object(module,'loaded_launchd_labels',return_value={label}), patch.object(module,'running_launchd_apps',return_value=apps):
            guard=self.guard()
            (cache/'own-new-child').write_bytes(b'own fixture')
            with patch.object(Path,'open',side_effect=AssertionError('no personal values read')), patch('sys.stdout',io.StringIO()):
                guard.check()
            created=self.login/'Library/HTTPStorages'/(domain+'.binarycookies'); created.parent.mkdir(); created.write_bytes(b'own fixture')
            with patch.object(Path,'open',side_effect=AssertionError('no personal values read')):
                with self.assertRaisesRegex(RuntimeError,'never copied or removed'): guard.check()
                with self.assertRaisesRegex(RuntimeError,'never copied or removed'): guard.finish({},wait=lambda _seconds:None)
            self.assertTrue(created.is_file())
            self.assertFalse((self.home/'.outside-backup').exists())

    def test_remindd_cache_notice_never_exempts_private_app_executable(self):
        label = 'com.apple.remindd'
        cache = self.login/'Library/Caches'/label
        cache.mkdir(parents=True)
        record = ('42', '/System/Library/PrivateFrameworks/ReminderKit.framework/Support/remindd', 'own start', label)
        for case in ['daemon', 'private_executable', 'restart', 'similar_label']:
            with self.subTest(case=case):
                active = record if case != 'private_executable' else ('42', str(self.home/'Applications/Own.app/Contents/MacOS/helper'), 'own start', label)
                records = {label: (active,)} if case != 'similar_label' else {label+'.other': ((record[0], record[1], record[2], label+'.other'),)}
                with patch.object(module, 'loaded_launchd_labels', return_value={label}), patch.object(module, 'running_launchd_apps', return_value=records) as running:
                    guard = self.guard()
                    if case == 'restart': running.return_value = {label: (('42', record[1], 'new start', label),)}
                    (cache/('own-'+case)).write_bytes(b'own synthetic fixture')
                    with patch.object(Path, 'open', side_effect=AssertionError('no personal contents read')), patch('sys.stdout', io.StringIO()) as output:
                        if case == 'daemon':
                            guard.check()
                            self.assertIn('label='+label, output.getvalue())
                        else:
                            with self.assertRaises(RuntimeError): guard.check()
                    self.assertFalse((self.home/'.outside-backup').exists())
                    (self.home/'outside-baseline.json').unlink()

    def test_loaded_other_agent_exact_preexisting_domain_is_notice_without_touching(self):
        path = self.prefs / 'us.synthetic.updater.plist'
        path.write_bytes(b'own fixture old')
        with patch.object(module, 'loaded_launchd_labels', return_value={'us.synthetic.updater'}, create=True):
            guard = self.guard()
            path.write_bytes(b'own fixture changed')
            with patch('sys.stdout', io.StringIO()) as output:
                guard.check()
            self.assertIn('label=us.synthetic.updater', output.getvalue())
            self.assertIn('mtime_utc=', output.getvalue())
            guard.finish({}, wait=lambda _seconds: None)
        self.assertEqual(path.read_bytes(), b'own fixture changed')
        self.assertFalse((self.home / '.outside-backup').exists())

    def test_loaded_label_never_exempts_owned_deleted_or_similarly_named_domain(self):
        for case in ['owned', 'deleted', 'similar', 'unloaded']:
            with self.subTest(case=case):
                path = self.prefs / ('us.synthetic.updater.extra.plist' if case == 'similar' else 'us.synthetic.updater.plist')
                path.write_bytes(b'own fixture old')
                with patch.object(module, 'loaded_launchd_labels', return_value={'us.synthetic.updater'}, create=True) as labels:
                    guard = self.guard({'us.synthetic'} if case == 'owned' else ())
                    if case == 'deleted': path.unlink()
                    else: path.write_bytes(b'own fixture changed')
                    if case == 'unloaded': labels.return_value = set()
                    with self.assertRaises(RuntimeError): guard.check()
                if path.exists(): path.unlink()
                (self.home / 'outside-baseline.json').unlink()

    def test_existing_help_cache_is_notice_without_reading_or_touching_it(self):
        cache = self.login / 'Library/Caches/com.apple.helpd'
        cache.mkdir(parents=True)
        guard = self.guard()
        child = cache / 'own-synthetic-index'; child.write_bytes(b'own fixture')
        with patch.object(Path, 'open', side_effect=AssertionError('no personal values read')), patch('sys.stdout', io.StringIO()) as output:
            guard.check()
        self.assertIn(str(cache), output.getvalue())
        self.assertIn('NOTICE', output.getvalue())
        guard.finish({}, wait=lambda _seconds: None)
        self.assertEqual(child.read_bytes(), b'own fixture')
        self.assertFalse((self.home / '.outside-backup').exists())

    def test_other_cache_directories_remain_stop(self):
        paths = [self.login / 'Library/Caches' / name for name in ['com.apple.helpd.extra', 'com.apple.other', 'own.other']]
        for path in paths: path.mkdir(parents=True)
        guard = self.guard()
        for path in paths:
            (path / 'own-synthetic').touch()
            with self.assertRaises(RuntimeError) as error: guard.check()
            self.assertIn(str(path), str(error.exception))

    def test_help_cache_links_owned_domain_and_removal_still_stop(self):
        cache = self.login / 'Library/Caches/com.apple.helpd'; cache.mkdir(parents=True)
        child = cache / 'own-synthetic'; child.touch()
        self.assertTrue(module.system_help_cache(child, self.login))
        linked = cache / 'linked'; linked.symlink_to(child)
        self.assertFalse(module.system_help_cache(linked, self.login))
        self.assertFalse(module.system_help_cache(self.login / 'Library/Application Support/com.apple.helpd', self.login))
        guard = self.guard({'com.apple.helpd'})
        (cache / 'another-own-synthetic').touch()
        with self.assertRaises(RuntimeError): guard.check()
        for path in [child, linked, cache / 'another-own-synthetic']: path.unlink()
        cache.rmdir()
        with self.assertRaises(RuntimeError): guard.check()

    def test_new_help_cache_is_never_copied_or_removed(self):
        guard = self.guard()
        cache = self.login / 'Library/Caches/com.apple.helpd'; cache.mkdir(parents=True)
        with self.assertRaisesRegex(RuntimeError, 'never copied or removed'):
            guard.finish({}, wait=lambda _seconds: None)
        self.assertTrue(cache.is_dir())
        self.assertFalse((self.home / '.outside-backup').exists())

    def test_existing_macos_recent_items_directory_is_notice_and_never_touched(self):
        recent = self.login / 'Library/Application Support/com.apple.sharedfilelist'
        recent.mkdir(parents=True)
        guard = self.guard()
        child = recent / 'synthetic.sfl3'
        child.write_bytes(b'own fixture')
        with patch.object(Path, 'open', side_effect=AssertionError('no personal values read')):
            with patch('sys.stdout', io.StringIO()) as output:
                guard.check()
        self.assertIn('modificata dal sistema, non toccata', output.getvalue())
        guard.finish({}, wait=lambda _seconds: None)
        self.assertEqual(child.read_bytes(), b'own fixture')
        self.assertFalse((self.home / '.outside-backup').exists())

    def test_recent_items_exception_is_exact_and_rejects_links_and_other_roots(self):
        recent = self.login / 'Library/Application Support/com.apple.sharedfilelist'
        recent.mkdir(parents=True)
        child = recent / 'synthetic.sfl3'
        child.touch()
        self.assertTrue(module.system_shared_file_list(recent, self.login))
        self.assertTrue(module.system_shared_file_list(child, self.login))
        for path in [recent.with_name(recent.name + '.extra'),
                     self.login / 'Library/Caches/com.apple.sharedfilelist']:
            path.mkdir(parents=True)
            self.assertFalse(module.system_shared_file_list(path, self.login))
        linked = recent / 'linked.sfl3'
        linked.symlink_to(child)
        self.assertFalse(module.system_shared_file_list(linked, self.login))
        escaped = recent / 'escaped'
        escaped.symlink_to(self.root, target_is_directory=True)
        (self.root / 'outside-synthetic').touch()
        self.assertFalse(module.system_shared_file_list(escaped / 'outside-synthetic', self.login))

    def test_new_recent_items_directory_is_never_backed_up_or_removed(self):
        guard = self.guard()
        recent = self.login / 'Library/Application Support/com.apple.sharedfilelist'
        recent.mkdir(parents=True)
        with self.assertRaisesRegex(RuntimeError, 'never copied or removed') as error:
            guard.finish({}, wait=lambda _seconds: None)
        self.assertIn(str(recent), str(error.exception))
        self.assertTrue(recent.is_dir())
        self.assertFalse((self.home / '.outside-backup').exists())

    def test_other_existing_support_directory_and_deleted_recent_items_still_stop(self):
        support = self.login / 'Library/Application Support'
        recent = support / 'com.apple.sharedfilelist'
        recent.mkdir(parents=True)
        other = support / 'com.apple.sharedfilelist.extra'
        other.mkdir()
        guard = self.guard()
        (other / 'synthetic').touch()
        with self.assertRaisesRegex(RuntimeError, r'com\.apple\.sharedfilelist\.extra'):
            guard.check()
        recent.rmdir()
        with self.assertRaisesRegex(RuntimeError, 'existing entries changed'):
            guard.check()

    def test_new_config_folder_is_backed_up_before_exact_removal(self):
        config = self.login / '.config'
        config.mkdir()
        old = config / 'existing'
        old.write_bytes(b'old synthetic data')
        guard = self.guard()
        new = config / 'new-app'
        new.mkdir()
        (new / 'settings').write_bytes(b'new synthetic data')
        guard.check()
        guard.finish({}, wait=lambda _seconds: None)
        self.assertFalse(new.exists())
        backup = self.home / '.outside-backup/.config/new-app/settings'
        self.assertEqual(backup.read_bytes(), b'new synthetic data')
        self.assertEqual(old.read_bytes(), b'old synthetic data')
        self.assertIn(str(new), (self.home / 'outside-cleanup-paths.txt').read_text())

    def test_existing_config_entry_change_stops_and_preserves_it(self):
        config = self.login / '.config'
        config.mkdir()
        old = config / 'com.apple.synthetic'
        old.touch()
        guard = self.guard()
        old.write_bytes(b'changed existing synthetic data')
        with self.assertRaisesRegex(RuntimeError, r'\.config/com.apple.synthetic'):
            guard.check()
        self.assertTrue(old.exists())

    def test_symlinked_config_root_stops_before_baseline(self):
        (self.login / '.config').symlink_to(self.root, target_is_directory=True)
        with self.assertRaisesRegex(RuntimeError, 'symlinked watched directory'):
            self.guard()
        self.assertFalse((self.home / 'outside-baseline.json').exists())

    def test_backup_precedes_defaults_delete_and_old_entries_are_preserved(self):
        old = self.prefs / 'org.example.old.plist'
        old.write_bytes(b'old synthetic data')
        (self.prefs / '.GlobalPreferences.plist').touch()
        guard = self.guard()
        new = self.prefs / 'org.example.new.plist'
        new.write_bytes(b'new synthetic data')
        def delete(args, **kwargs):
            backup = self.home / '.outside-backup/Library/Preferences' / new.name
            self.assertEqual(backup.read_bytes(), new.read_bytes())
            self.assertEqual(args, ['/usr/bin/defaults', 'delete', 'org.example.new'])
            self.assertEqual(kwargs['env']['HOME'], str(self.login))
            self.assertNotIn('CFFIXED_USER_HOME', kwargs['env'])
            self.assertIn(str(new), (self.home / 'outside-cleanup-paths.txt').read_text())
            new.unlink()
            return SimpleNamespace(returncode=0)
        waited = []
        with patch('sys.stdout', io.StringIO()) as receipt:
            guard.check()
            guard.finish({'HOME': str(self.home), 'CFFIXED_USER_HOME': str(self.home)}, wait=waited.append, run=delete)
        self.assertTrue(waited)
        self.assertFalse(new.exists())
        self.assertEqual(old.read_bytes(), b'old synthetic data')
        self.assertIn('CREATED', receipt.getvalue())
        self.assertIn('BACKUP', receipt.getvalue())
        self.assertIn('REMOVED', receipt.getvalue())
        self.assertNotIn('synthetic data', receipt.getvalue())

    def test_new_folder_backup_does_not_follow_links_and_preserves_old_folder(self):
        support = self.login / 'Library/Application Support'
        support.mkdir()
        old = support / 'old-app'
        old.mkdir()
        (old / 'keep').write_bytes(b'baseline')
        guard = self.guard()
        new = support / 'new-app'
        new.mkdir()
        (new / 'payload').write_bytes(b'synthetic')
        (new / 'link').symlink_to(old, target_is_directory=True)
        guard.finish({}, wait=lambda _seconds: None)
        backup = self.home / '.outside-backup/Library/Application Support/new-app'
        self.assertEqual((backup / 'payload').read_bytes(), b'synthetic')
        self.assertTrue((backup / 'link').is_symlink())
        self.assertEqual((old / 'keep').read_bytes(), b'baseline')
        self.assertFalse(new.exists())

    def test_existing_change_and_removal_stop_without_reading_or_deleting_the_entry(self):
        old = self.prefs / 'org.example.old.plist'
        old.write_bytes(b'baseline')
        guard = self.guard()
        for remove in (False, True):
            with self.subTest(remove=remove):
                old.unlink() if remove else old.write_bytes(b'changed')
                with patch.object(Path, 'open', side_effect=AssertionError('no baseline values read')):
                    with self.assertRaisesRegex(RuntimeError, 'existing entries changed'):
                        guard.check()

    def test_closed_apple_agent_names_are_notice_only_when_existing_and_not_owned(self):
        names = [name + '.plist' for name in ('ContextStoreAgent', 'TokenBucketRateLimiter',
                 'diagnostics_agent', 'familycircled', 'knowledge-agent', 'pbs',
                 'siriknowledged', 'mbuseragent', 'sharedfilelistd', 'loginwindow')]
        names.append('systemgroup.com.apple.synthetic.plist')
        for name in names:
            (self.prefs / name).touch()
        guard = self.guard(['pbs'])
        for name in names:
            if name != 'pbs.plist':
                (self.prefs / name).write_bytes(b'synthetic change')
        guard.check()
        (self.prefs / 'pbs.plist').write_bytes(b'owned app')
        with self.assertRaisesRegex(RuntimeError, 'pbs.plist'):
            guard.check()

    def test_nearby_names_and_deleted_system_agent_still_stop(self):
        known = self.prefs / 'ContextStoreAgent.plist'
        nearby = self.prefs / 'ContextStoreAgent.extra.plist'
        known.touch()
        nearby.touch()
        guard = self.guard()
        nearby.write_bytes(b'changed')
        with self.assertRaisesRegex(RuntimeError, 'ContextStoreAgent.extra'):
            guard.check()
        nearby.write_bytes(b'changed again')
        known.unlink()
        with self.assertRaisesRegex(RuntimeError, 'ContextStoreAgent.plist'):
            guard.check()

    def test_app_identity_remains_protected_after_native_uninstall(self):
        owned = self.prefs / 'pbs.plist'
        owned.touch()
        identities = ['pbs']
        guard = self.guard(identities)
        guard.check()  # Bundle metadata is present while installed.
        identities.clear()  # Native remove has removed the private app bundle.
        owned.write_bytes(b'changed after uninstall')
        with self.assertRaisesRegex(RuntimeError, 'pbs.plist'):
            guard.check()

    def test_existing_apple_noise_is_recorded_but_owned_helper_is_blocked(self):
        system = self.prefs / 'com.apple.system.plist'
        helper = self.prefs / 'com.apple.synthetic-helper.plist'
        system.touch()
        helper.touch()
        caches = self.login / 'Library/Caches'
        caches.mkdir()
        cache = caches / 'com.apple.nsservicescache.plist'
        cache.touch()
        guard = self.guard(['com.apple.synthetic-helper'])
        system.write_bytes(b'noise')
        cache.write_bytes(b'noise')
        with patch('sys.stdout', io.StringIO()) as receipt:
            guard.check()
        self.assertIn(str(system), receipt.getvalue())
        self.assertIn(str(cache), receipt.getvalue())
        helper.write_bytes(b'app')
        with self.assertRaises(RuntimeError) as error:
            guard.check()
        self.assertIn(str(helper), str(error.exception))

    def test_reappearance_after_wait_fails_and_keeps_backup(self):
        guard = self.guard()
        new = self.prefs / 'com.apple.new.plist'
        new.touch()
        def delete(*_args, **_kwargs):
            new.unlink()
            return SimpleNamespace(returncode=0)
        def recreate(_seconds):
            new.touch()
        with self.assertRaisesRegex(RuntimeError, 'reappeared'):
            guard.finish({}, wait=recreate, run=delete)
        self.assertTrue(new.exists())
        self.assertTrue((self.home / '.outside-backup/Library/Preferences' / new.name).exists())

    def test_copy_failure_never_deletes_the_new_entry(self):
        guard = self.guard()
        new = self.prefs / 'org.example.new.plist'
        new.touch()
        with patch.object(module.shutil, 'copy2', side_effect=OSError('synthetic disk error')), patch.object(module.subprocess, 'run') as delete:
            with self.assertRaises(OSError):
                guard.finish({}, wait=lambda _seconds: None, run=delete)
            delete.assert_not_called()
        self.assertTrue(new.exists())

    def test_second_backup_failure_leaves_both_new_entries_in_place(self):
        guard = self.guard()
        first = self.prefs / 'org.example.a.plist'
        second = self.prefs / 'org.example.b.plist'
        first.touch()
        second.touch()
        real_copy = module.shutil.copy2
        def copy(source, destination, **kwargs):
            if source == second:
                raise OSError('synthetic second-copy failure')
            return real_copy(source, destination, **kwargs)
        with patch.object(module.shutil, 'copy2', side_effect=copy), patch.object(module.subprocess, 'run') as delete:
            with self.assertRaises(OSError):
                guard.finish({}, wait=lambda _seconds: None, run=delete)
            delete.assert_not_called()
        self.assertTrue(first.exists())
        self.assertTrue(second.exists())
        self.assertTrue((self.home / 'outside-baseline.json').exists())

    def test_new_byhost_file_cannot_delete_a_preexisting_domain(self):
        old = self.prefs / 'org.example.old.plist'
        old.touch()
        byhost = self.prefs / 'ByHost'
        byhost.mkdir()
        guard = self.guard()
        new = byhost / 'org.example.old.12345678-1234-1234-1234-123456789abc.plist'
        new.touch()
        with patch.object(module.subprocess, 'run') as delete:
            with self.assertRaisesRegex(RuntimeError, 'existing domain'):
                guard.finish({}, wait=lambda _seconds: None, run=delete)
            delete.assert_not_called()
        self.assertTrue(old.exists())
        self.assertTrue(new.exists())

    def test_new_top_level_symlink_is_never_followed_or_removed(self):
        guard = self.guard()
        target = self.root / 'unrelated'
        target.write_bytes(b'synthetic untouched')
        link = self.prefs / 'org.example.new.plist'
        link.symlink_to(target)
        with self.assertRaisesRegex(RuntimeError, 'unsafe new entry'):
            guard.finish({}, wait=lambda _seconds: None)
        self.assertTrue(link.is_symlink())
        self.assertEqual(target.read_bytes(), b'synthetic untouched')

    def test_new_global_alias_cannot_delete_personal_global_preferences(self):
        guard = self.guard()
        new = self.prefs / 'NSGlobalDomain.plist'
        new.touch()
        with patch.object(module.subprocess, 'run') as delete:
            with self.assertRaisesRegex(RuntimeError, 'identify new preference domain'):
                guard.finish({}, wait=lambda _seconds: None, run=delete)
            delete.assert_not_called()
        self.assertTrue(new.exists())

    def test_absent_cached_domain_still_removes_only_the_backed_new_file(self):
        guard = self.guard()
        new = self.prefs / 'org.example.empty.plist'
        new.touch()
        def absent(*args, **kwargs):
            self.assertTrue((self.home / '.outside-backup/Library/Preferences' / new.name).exists())
            return SimpleNamespace(returncode=1, stderr=b'Domain (org.example.empty) not found.\nDefaults have not been changed.\n')
        guard.finish({}, wait=lambda _seconds: None, run=absent)
        self.assertFalse(new.exists())

    def assert_defaults_error_preserves_backup_and_entry(self, diagnostic):
        guard = self.guard()
        new = self.prefs / 'org.example.new.plist'
        new.touch()
        with self.assertRaisesRegex(RuntimeError, 'defaults delete failed'):
            guard.finish({}, wait=lambda _seconds: None,
                         run=lambda *_args, **_kwargs: SimpleNamespace(returncode=1, stderr=diagnostic))
        self.assertTrue(new.exists())
        self.assertTrue((self.home / '.outside-backup/Library/Preferences' / new.name).exists())

    def test_defaults_permission_error_preserves_backup_and_entry(self):
        self.assert_defaults_error_preserves_backup_and_entry(b'Permission denied')

    def test_missing_other_domain_cannot_authorize_removal(self):
        self.assert_defaults_error_preserves_backup_and_entry(
            b'Domain (org.example.someone-else) not found.\nDefaults have not been changed.')

    def test_new_mounted_entry_is_never_copied_or_removed(self):
        caches = self.login / 'Library/Caches'
        caches.mkdir()
        guard = self.guard()
        new = caches / 'new-mount'
        new.mkdir()
        with patch.object(module.os.path, 'ismount', side_effect=lambda path: path == new), patch.object(module.shutil, 'copytree') as copy:
            with self.assertRaisesRegex(RuntimeError, 'mounted new entry'):
                guard.finish({}, wait=lambda _seconds: None)
            copy.assert_not_called()
        self.assertTrue(new.exists())


if __name__ == '__main__':
    unittest.main()
