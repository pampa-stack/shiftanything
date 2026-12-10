"""Own recursive metadata fixtures. Never inspect a personal directory or app."""
import contextlib
import errno
import importlib.util
import io
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location('recursive_cleanup', Path(__file__).with_name('new_entry_cleanup.py'))
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)


class RecursiveSnapshotTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.login = self.root / 'login'
        self.home = self.root / 'private'
        self.home.mkdir()
        (self.home / '.shift280-profile').touch()
        self.stack = contextlib.ExitStack()
        self.addCleanup(self.stack.close)
        self.stack.enter_context(patch.object(m, 'loaded_launchd_labels', return_value=frozenset()))
        self.stack.enter_context(patch.object(m, 'running_launchd_apps', return_value={}))

    def guard(self, domains=()):
        return m.NewEntryCleanup(self.login, self.home, lambda _home: set(domains))

    def test_existing_sentry_project_changes_are_named_without_reading_or_cleanup(self):
        project = self.login / 'Library/Caches/io.sentry' / ('a' * 40)
        deep = project / 'envelopes'
        deep.mkdir(parents=True)
        old = project / 'session.current'; old.write_bytes(b'own old fixture')
        guard = self.guard()
        old.write_bytes(b'own changed fixture')
        new = deep / 'own-envelope'; new.touch()
        with patch.object(Path, 'open', side_effect=AssertionError('no personal contents')), patch('sys.stdout', io.StringIO()) as output:
            guard.check()
            guard.finish({}, wait=lambda _seconds: None)
        self.assertIn('NOTICE existing Sentry project', output.getvalue())
        self.assertIn(str(old), output.getvalue())
        self.assertIn(str(new), output.getvalue())
        self.assertNotIn('own changed fixture', output.getvalue())
        self.assertEqual(old.read_bytes(), b'own changed fixture')
        self.assertTrue(new.is_file())
        self.assertFalse((self.home / '.outside-backup').exists())

    def test_new_sentry_project_or_direct_file_is_stop_and_never_cleaned(self):
        for case in ['project', 'direct_file', 'whole_cache']:
            with self.subTest(case=case), tempfile.TemporaryDirectory() as temporary:
                login = Path(temporary) / 'login'; home = Path(temporary) / 'private'
                home.mkdir(); (home / '.shift280-profile').touch()
                cache = login / 'Library/Caches/io.sentry'
                if case != 'whole_cache':
                    (cache / ('a' * 40)).mkdir(parents=True)
                guard = m.NewEntryCleanup(login, home, lambda _home: set())
                new = cache / ('direct-file' if case == 'direct_file' else 'b' * 40 + '/envelopes/own-file')
                new.parent.mkdir(parents=True, exist_ok=True); new.touch()
                with patch.object(Path, 'open', side_effect=AssertionError('no personal contents')):
                    with self.assertRaises(RuntimeError):
                        guard.check()
                    with self.assertRaises(RuntimeError):
                        guard.finish({}, wait=lambda _seconds: None)
                self.assertTrue(new.is_file())
                self.assertFalse((home / '.outside-backup').exists())

    def test_sentry_exception_rejects_links_removal_other_roots_and_near_names(self):
        for case in ['link', 'removal', 'other_root', 'near_name', 'not_hash', 'replacement']:
            with self.subTest(case=case), tempfile.TemporaryDirectory() as temporary:
                login = Path(temporary) / 'login'; home = Path(temporary) / 'private'
                home.mkdir(); (home / '.shift280-profile').touch()
                folder = 'WebKit' if case == 'other_root' else 'Caches'
                cache = login / 'Library' / folder / ('io.sentry.extra' if case == 'near_name' else 'io.sentry')
                project = cache / ('not-a-hash' if case == 'not_hash' else 'a' * 40)
                project.mkdir(parents=True); file = project / 'session.current'; file.touch()
                guard = m.NewEntryCleanup(login, home, lambda _home: set())
                if case == 'removal': file.unlink()
                elif case == 'link':
                    target = Path(temporary) / 'own-target'; target.touch()
                    file.unlink(); file.symlink_to(target)
                elif case == 'replacement':
                    project.rename(cache / 'own-moved-project')
                    project.mkdir(); file.touch()
                else: file.write_bytes(b'own changed fixture')
                with patch.object(Path, 'open', side_effect=AssertionError('no personal contents')):
                    with self.assertRaises(RuntimeError): guard.check()

    def test_system_preference_replaced_by_symlink_is_never_a_notice(self):
        file = self.login / 'Library/Preferences/com.apple.own-fixture.plist'
        file.parent.mkdir(parents=True)
        file.touch()
        guard = self.guard()
        target = self.root / 'own-outside'
        target.write_bytes(b'own fixture never read by guard')
        file.unlink(); file.symlink_to(target)
        with patch.object(Path, 'open', side_effect=AssertionError('no personal contents')):
            with self.assertRaises(RuntimeError) as error:
                guard.check()
        self.assertIn(str(file), str(error.exception))
        self.assertTrue(file.is_symlink())

    def test_existing_deep_file_change_is_stop_without_reading_contents(self):
        file = self.login / 'Library/Application Support/Own/Existing/deeper/settings'
        file.parent.mkdir(parents=True)
        file.write_bytes(b'own old fixture')
        guard = self.guard()
        file.write_bytes(b'own changed fixture')
        with patch.object(Path, 'open', side_effect=AssertionError('no personal contents')):
            with self.assertRaises(RuntimeError) as error:
                guard.check()
        self.assertIn(str(file), str(error.exception))
        self.assertEqual(file.read_bytes(), b'own changed fixture')

    def test_new_deep_file_stops_and_is_never_backed_up_or_removed(self):
        folder = self.login / '.config/Own/Existing/deeper'
        folder.mkdir(parents=True)
        guard = self.guard()
        before = folder.stat()
        file = folder / 'new-settings'
        file.write_bytes(b'own new fixture')
        os.utime(folder, ns=(before.st_atime_ns, before.st_mtime_ns))
        with patch.object(Path, 'open', side_effect=AssertionError('no personal contents')):
            with self.assertRaises(RuntimeError) as error:
                guard.check()
            self.assertIn(str(file), str(error.exception))
            with self.assertRaises(RuntimeError) as error:
                guard.finish({}, wait=lambda _seconds: None)
            self.assertIn(str(file), str(error.exception))
        self.assertTrue(file.is_file())
        self.assertFalse((self.home / '.outside-backup').exists())

    def test_snapshot_records_all_metadata_without_following_symlinks(self):
        directory = self.login / 'Library/Preferences/Own/deeper'
        directory.mkdir(parents=True)
        file = directory / 'not-a-plist'
        file.write_bytes(b'own fixture')
        outside = self.root / 'outside'
        outside.mkdir()
        (outside / 'not-watched').touch()
        link = directory / 'external'
        link.symlink_to(outside, target_is_directory=True)
        loop = directory / 'loop'
        loop.symlink_to(directory, target_is_directory=True)
        with patch.object(Path, 'open', side_effect=AssertionError('metadata only')):
            result = m.entry_snapshot(self.login)
        self.assertIn(str(file), result)
        self.assertIn(str(link), result)
        self.assertIn(str(loop), result)
        self.assertNotIn(str(link / 'not-watched'), result)
        self.assertNotIn(str(loop / file.name), result)
        before = result[str(file)]
        file.write_bytes(b'own changed longer fixture')
        self.assertNotEqual(before, m.entry_snapshot(self.login)[str(file)])

    def test_notice_reports_each_nested_file_without_reading_or_cleaning_it(self):
        for kind in ['recent', 'help', 'running_cache']:
            with self.subTest(kind=kind), tempfile.TemporaryDirectory() as temporary:
                login = Path(temporary) / 'login'
                home = Path(temporary) / 'private'
                home.mkdir()
                (home / '.shift280-profile').touch()
                root = login / ('Library/Application Support/com.apple.sharedfilelist' if kind == 'recent'
                                else 'Library/Caches/' + ('com.apple.helpd' if kind == 'help' else 'org.own.other'))
                deep = root / 'Existing/deeper'
                deep.mkdir(parents=True)
                old = deep / 'old-file'
                old.write_bytes(b'own old fixture')
                label = 'application.org.own.other.1.2'
                apps = {'org.own.other': (('42', '/own/Other.app/Contents/MacOS/Other', 'own start', label),)}
                with patch.object(m, 'loaded_launchd_labels', return_value={label}), patch.object(m, 'running_launchd_apps', return_value=apps):
                    guard = m.NewEntryCleanup(login, home, lambda _home: set())
                    old.write_bytes(b'own changed fixture')
                    new = deep / 'new-file'
                    new.write_bytes(b'own new fixture')
                    with patch.object(Path, 'open', side_effect=AssertionError('no personal contents')), patch('sys.stdout', io.StringIO()) as output:
                        guard.check()
                        guard.finish({}, wait=lambda _seconds: None)
                    self.assertIn('NOTICE', output.getvalue())
                    self.assertIn(str(old), output.getvalue())
                    self.assertIn(str(new), output.getvalue())
                    self.assertNotIn('own changed fixture', output.getvalue())
                self.assertEqual(old.read_bytes(), b'own changed fixture')
                self.assertTrue(new.is_file())
                self.assertFalse((home / '.outside-backup').exists())

    def test_deep_removal_is_stop_even_when_parent_metadata_is_restored(self):
        file = self.login / 'Library/WebKit/Own/Existing/deep-file'
        file.parent.mkdir(parents=True)
        file.touch()
        guard = self.guard()
        before = file.parent.stat()
        file.unlink()
        os.utime(file.parent, ns=(before.st_atime_ns, before.st_mtime_ns))
        with self.assertRaises(RuntimeError) as error:
            guard.check()
        self.assertIn(str(file), str(error.exception))

    def test_running_app_named_storage_reports_every_nested_change_without_touching(self):
        domain = 'org.own.synthetic'
        label = 'application.' + domain + '.1.2'
        record = ('42', '/own/Synthetic.app/Contents/MacOS/OwnExe', 'own start', label, ('Own Stats', 'OwnExe'))
        for folder in ['Application Support', 'Caches', 'HTTPStorages', 'Containers']:
            for name in [domain, 'Own Stats', 'OwnExe']:
                with self.subTest(folder=folder, name=name), tempfile.TemporaryDirectory() as temporary:
                    login = Path(temporary) / 'login'
                    home = Path(temporary) / 'private'
                    home.mkdir(); (home / '.shift280-profile').touch()
                    deep = login / 'Library' / folder / name / 'Existing/deeper'
                    deep.mkdir(parents=True)
                    old = deep / 'old.log'; old.write_bytes(b'own old fixture')
                    with patch.object(m, 'loaded_launchd_labels', return_value={label}), patch.object(m, 'running_launchd_apps', return_value={domain: (record,)}):
                        guard = m.NewEntryCleanup(login, home, lambda _home: set())
                        old.write_bytes(b'own changed fixture')
                        new = deep / 'new.log'; new.touch()
                        with patch.object(Path, 'open', side_effect=AssertionError('no personal contents')), patch('sys.stdout', io.StringIO()) as output:
                            guard.check()
                            guard.finish({}, wait=lambda _seconds: None)
                        self.assertIn(str(old), output.getvalue())
                        self.assertIn(str(new), output.getvalue())
                        self.assertIn('pid=42', output.getvalue())
                    self.assertTrue(new.is_file())
                    self.assertEqual(old.read_bytes(), b'own changed fixture')
                    self.assertFalse((home / '.outside-backup').exists())

    def test_named_app_storage_stays_stop_for_owned_restarted_new_private_or_near_names(self):
        domain = 'org.own.synthetic'; label = 'application.' + domain + '.1.2'
        record = ('42', '/own/Synthetic.app/Contents/MacOS/OwnExe', 'own start', label, ('Own Stats', 'OwnExe'))
        for case in ['owned', 'restarted', 'new_process', 'private_executable', 'near_name', 'other_root']:
            with self.subTest(case=case), tempfile.TemporaryDirectory() as temporary:
                login = Path(temporary) / 'login'; home = Path(temporary) / 'private'
                home.mkdir(); (home / '.shift280-profile').touch()
                active = record if case != 'private_executable' else (record[0], str(home / 'Applications/Own.app/Contents/MacOS/Own'), *record[2:])
                folder = 'WebKit' if case == 'other_root' else 'Application Support'
                name = 'Own Stats extra' if case == 'near_name' else 'Own Stats'
                file = login / 'Library' / folder / name / 'Existing/deep.log'
                file.parent.mkdir(parents=True); file.touch()
                with patch.object(m, 'loaded_launchd_labels', return_value={label}), patch.object(m, 'running_launchd_apps', return_value={} if case == 'new_process' else {domain: (active,)}) as running:
                    guard = m.NewEntryCleanup(login, home, lambda _home: {domain} if case == 'owned' else set())
                    if case == 'new_process': running.return_value = {domain: (record,)}
                    if case == 'restarted': running.return_value = {domain: ((record[0], record[1], 'new start', *record[3:]),)}
                    file.write_bytes(b'own changed fixture')
                    with self.assertRaises(RuntimeError) as error:
                        guard.check()
                    self.assertIn(str(file), str(error.exception))
                    self.assertFalse((home / '.outside-backup').exists())

    def test_only_stable_eperm_inside_library_is_an_explicit_metadata_notice(self):
        directory = self.login / 'Library/Application Support/Protected/deeper'
        directory.mkdir(parents=True)
        (directory / 'unreadable-child').touch()
        original = m.os.scandir
        def scan(path):
            if Path(path) == directory:
                raise PermissionError(errno.EPERM, 'own protected fixture', str(path))
            return original(path)
        with patch.object(m.os, 'scandir', side_effect=scan), patch('sys.stdout', io.StringIO()) as output:
            guard = self.guard()
            self.assertTrue(m.opaque_tcc(guard.before[str(directory)]))
            self.assertNotIn(str(directory / 'unreadable-child'), guard.before)
            with patch.object(Path, 'open', side_effect=AssertionError('no personal contents')):
                guard.check()
                guard.finish({}, wait=lambda _seconds: None)
        self.assertIn('BASELINE non leggibile per TCC', output.getvalue())
        self.assertIn('FINAL NOTICE non leggibile per TCC, invariata', output.getvalue())
        self.assertIn(str(directory), output.getvalue())
        self.assertIn('stat=', output.getvalue())
        self.assertFalse((self.home / '.outside-backup').exists())

    def test_opaque_directory_stat_or_error_change_is_stop_even_in_notice_tree(self):
        directory = self.login / 'Library/Caches/com.apple.helpd'
        directory.mkdir(parents=True)
        original = m.os.scandir
        state = ['opaque']
        def scan(path):
            if Path(path) == directory and state[0] != 'readable':
                code = errno.EACCES if state[0] == 'different_error' else errno.EPERM
                raise PermissionError(code, 'own protected fixture', str(path))
            return original(path)
        with patch.object(m.os, 'scandir', side_effect=scan):
            guard = self.guard()
            for change in ['readable', 'different_error', 'metadata']:
                with self.subTest(change=change):
                    state[0] = change if change != 'metadata' else 'opaque'
                    if change == 'metadata':
                        (directory / 'own-change').touch()
                    with self.assertRaises(RuntimeError) as error:
                        guard.check()
                    self.assertIn(str(directory), str(error.exception))

    def test_other_errors_and_eperm_outside_library_are_never_skipped(self):
        original = m.os.scandir
        for folder, code in [('Library/Caches/Own', errno.EACCES),
                             ('Library/Caches/Own', errno.EIO),
                             ('.config/Own', errno.EPERM)]:
            with self.subTest(folder=folder, code=code):
                directory = self.login / folder
                directory.mkdir(parents=True, exist_ok=True)
                def scan(path):
                    if Path(path) == directory:
                        raise OSError(code, 'own unreadable fixture', str(path))
                    return original(path)
                with patch.object(m.os, 'scandir', side_effect=scan):
                    with self.assertRaises(RuntimeError) as error:
                        self.guard()
                self.assertIn(str(directory), str(error.exception))
                self.assertFalse((self.home / 'outside-baseline.json').exists())

    def test_recursive_scan_error_is_stop_with_path_without_silent_skip(self):
        directory = self.login / 'Library/Caches/Own/Existing'
        directory.mkdir(parents=True)
        original = m.os.scandir
        def scan(path):
            if Path(path) == directory:
                raise PermissionError('own synthetic unreadable directory')
            return original(path)
        with patch.object(m.os, 'scandir', side_effect=scan):
            with self.assertRaises(RuntimeError) as error:
                self.guard()
        self.assertIn(str(directory), str(error.exception))
        self.assertFalse((self.home / 'outside-baseline.json').exists())


if __name__ == '__main__':
    unittest.main()
