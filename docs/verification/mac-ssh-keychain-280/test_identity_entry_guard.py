"""Own metadata fixtures for MAIN's explicit identifier policy; no personal data."""
import errno
import io
import os
import stat
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import identity_entry_guard as m


class IdentityEntryGuardTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.login = self.root / 'login'; self.home = self.root / 'private'
        self.home.mkdir(); (self.home / '.shift280-profile').touch()
        self.folder = self.login / 'Library/Application Support/Existing/deeper'
        self.folder.mkdir(parents=True)

    def guard(self, identifiers=None, collect=lambda _home: set(), **options):
        return m.IdentityEntryGuard(self.login, self.home,
                                    identifiers or {'org.own.application', 'Own App', 'OwnExe', 'OWNTEAM42', 'Own Publisher'}, collect, **options)

    def test_identifiers_stop_at_any_depth_case_insensitive_without_reading(self):
        guard = self.guard()
        for name in ['prefix-ORG.OWN.APPLICATION.suffix', 'Own aPP-data', 'ownexe.log', 'ownteam42.tmp', 'own publisher-cache']:
            with self.subTest(name=name):
                file = self.folder / name; file.touch()
                with patch.object(Path, 'open', side_effect=AssertionError('no personal contents')):
                    with self.assertRaises(RuntimeError) as error: guard.check()
                self.assertIn(str(file), str(error.exception)); file.unlink()

    def test_unrelated_deep_new_changed_and_removed_files_are_named_metadata_not_cleaned(self):
        old = self.folder / 'system-state'; old.touch()
        removed = self.folder / 'system-removed'; removed.touch()
        guard = self.guard()
        old.write_bytes(b'own fixture changed'); removed.unlink()
        new = self.folder / 'system-new'; new.touch()
        with patch.object(Path, 'open', side_effect=AssertionError('no personal contents')), patch('sys.stdout', io.StringIO()) as output:
            guard.check(); guard.finish({}, wait=lambda _seconds: None)
        for file in [old, new, removed]: self.assertIn(str(file), output.getvalue())
        self.assertIn('type=regular', output.getvalue()); self.assertIn('size=', output.getvalue())
        self.assertIn('type=absent', output.getvalue())
        self.assertNotIn('own fixture changed', output.getvalue())
        self.assertTrue(new.is_file()); self.assertFalse((self.home / '.outside-backup').exists())

    def test_any_new_first_level_entry_stops_and_survives_finish(self):
        guard = self.guard()
        new = self.login / 'Library/Application Support/new-other-app'; new.mkdir()
        with patch.object(Path, 'open', side_effect=AssertionError('no personal contents')):
            with self.assertRaises(RuntimeError): guard.check()
            with self.assertRaises(RuntimeError): guard.finish({}, wait=lambda _seconds: None)
        self.assertTrue(new.is_dir()); self.assertFalse((self.home / '.outside-backup').exists())

    def test_recreated_deep_socket_and_pipe_are_metadata_notice_without_cleanup(self):
        file = self.folder / 'other-service'; file.touch()
        original = m.entry_snapshot
        for kind in (stat.S_IFSOCK, stat.S_IFIFO):
            with self.subTest(kind=kind):
                self.home = self.root / ('private-special-' + str(kind))
                self.home.mkdir(); (self.home / '.shift280-profile').touch()
                before = original(self.login)
                value = before[str(file)]
                before[str(file)] = (value[0], value[1], kind | 0o600, *value[3:])
                after = dict(before)
                after[str(file)] = (value[0], value[1] + 1, kind | 0o600, *value[3:])
                with patch.object(m, 'entry_snapshot', side_effect=[before, after]), patch('sys.stdout', io.StringIO()) as output:
                    guard = self.guard()
                    with patch.object(Path, 'open', side_effect=AssertionError('no personal contents')):
                        guard.check()
                self.assertIn('NOTICE unrelated metadata', output.getvalue())
                self.assertIn(str(file), output.getvalue())
                self.assertTrue(file.is_file()); self.assertFalse((self.home / '.outside-backup').exists())

    def test_new_socket_or_pipe_at_first_level_or_with_app_name_stops(self):
        original = m.entry_snapshot
        for kind in (stat.S_IFSOCK, stat.S_IFIFO):
            for index, path in enumerate((self.login / 'Library/Application Support/other-service', self.folder / 'ORG.OWN.APPLICATION-service')):
                with self.subTest(kind=kind, path=path):
                    self.home = self.root / ('private-blocked-' + str(kind) + '-' + str(index))
                    self.home.mkdir(); (self.home / '.shift280-profile').touch()
                    before = original(self.login); after = dict(before)
                    after[str(path)] = (1, 2, kind | 0o600, 0, 3, 4)
                    with patch.object(m, 'entry_snapshot', side_effect=[before, after]):
                        guard = self.guard()
                        with self.assertRaises(RuntimeError) as error: guard.check()
                    self.assertIn(str(path), str(error.exception))

    def test_new_or_retargeted_deep_symlink_stays_stop(self):
        link = self.folder / 'other-link'; guard = self.guard()
        link.symlink_to(self.root / 'one')
        with self.assertRaises(RuntimeError): guard.check()
        self.home = self.root / 'private-second-link'
        self.home.mkdir(); (self.home / '.shift280-profile').touch()
        guard = self.guard(); link.unlink(); link.symlink_to(self.root / 'two')
        with self.assertRaises(RuntimeError): guard.check()

    def test_existing_identified_entry_is_stop_before_any_app(self):
        file = self.folder / 'ORG.OWN.APPLICATION-cache'; file.touch()
        with self.assertRaises(RuntimeError) as error: self.guard()
        self.assertIn(str(file), str(error.exception))

    def test_identifiers_discovered_later_still_stop_and_survive_uninstall(self):
        collected = set()
        guard = self.guard(collect=lambda _home: collected)
        file = self.folder / 'helper.bundle.id-cache'; file.touch()
        guard.check()
        collected.add('helper.bundle.id')
        with self.assertRaises(RuntimeError): guard.check()
        collected.clear()
        with self.assertRaises(RuntimeError): guard.finish({}, wait=lambda _seconds: None)
        self.assertTrue(file.is_file())

    def test_eprem_stat_change_is_notice_with_both_states_but_owned_name_stops(self):
        directory = self.login / 'Library/Containers/protected.other/Data'
        directory.mkdir(parents=True)
        original = m.entry_snapshot
        def snapshot(login):
            with patch('new_entry_cleanup.os.scandir', side_effect=scan): return original(login)
        real_scan = os.scandir
        def scan(path):
            if Path(path) == directory: raise PermissionError(errno.EPERM, 'own protected fixture', str(path))
            return real_scan(path)
        with patch.object(m, 'entry_snapshot', side_effect=snapshot), patch('sys.stdout', io.StringIO()) as output:
            guard = self.guard(tcc_clear=lambda _identifiers, _directory: True); (directory / 'own-change').touch()
            guard.check(); guard.finish({}, wait=lambda _seconds: None)
        self.assertIn(str(directory), output.getvalue()); self.assertIn('before_stat=', output.getvalue())
        self.assertIn('after_stat=', output.getvalue()); self.assertIn('errno=EPERM', output.getvalue())

    def test_changed_opaque_directory_stops_without_confirmed_zero_tcc_grants_and_prompts(self):
        directory = self.login / 'Library/Containers/protected.other/Data'
        directory.mkdir(parents=True)
        before = m.entry_snapshot(self.login)
        value = before[str(directory)]
        before[str(directory)] = (*value[:6], 'unreadable:TCC:EPERM')
        after = dict(before)
        after[str(directory)] = (value[0], value[1], value[2], value[3] + 1, *value[4:6], 'unreadable:TCC:EPERM')
        with patch.object(m, 'entry_snapshot', side_effect=[before, after]):
            guard = self.guard()
            with self.assertRaises(RuntimeError) as error: guard.check()
        self.assertIn(str(directory), str(error.exception))
        self.assertTrue(directory.is_dir()); self.assertFalse((self.home / '.outside-backup').exists())

    def test_owned_opaque_path_stops_even_with_confirmed_zero_tcc(self):
        directory = self.folder / 'org.own.application' / 'Data'
        directory.mkdir(parents=True)
        before = m.entry_snapshot(self.login)
        value = before[str(directory)]
        before[str(directory)] = (*value[:6], 'unreadable:TCC:EPERM')
        with patch.object(m, 'entry_snapshot', return_value=before):
            with self.assertRaises(RuntimeError) as error:
                self.guard(tcc_clear=lambda _identifiers, _directory: True)
        self.assertIn(str(directory.parent), str(error.exception))

    def test_symlink_swap_and_unreadable_error_stay_stop(self):
        file = self.folder / 'system-state'; file.touch(); guard = self.guard()
        file.unlink(); file.symlink_to(self.root / 'outside')
        with self.assertRaises(RuntimeError): guard.check()
        file.unlink()
        with patch.object(m, 'entry_snapshot', side_effect=RuntimeError('STOP own read error')):
            with self.assertRaises(RuntimeError): guard.check()

    def test_new_owned_entry_after_final_wait_cannot_pass(self):
        guard = self.guard()
        with self.assertRaises(RuntimeError):
            guard.finish({}, wait=lambda _seconds: (self.folder / 'org.own.application-late').touch())

    def test_seed_requires_both_matching_signed_receipts_and_preserves_old_signer(self):
        recipe = dict(id='own-app', name='Own App', mac_bundle_name='Own App', packages=[])
        for team, signer in [('OWNTEAM42', 'Own Publisher'), ('OTHERTEAM42', 'Previous Publisher')]:
            recipe['packages'].append(dict(identity={'CFBundleIdentifier': 'org.own.application', 'CFBundleExecutable': 'OwnExe'},
                signature_identity=['TeamIdentifier=' + team], gatekeeper=['source=Notarized Developer ID',
                'origin=Developer ID Application: ' + signer + ' (' + team + ')']))
        identifiers = m.reviewed_identifiers(recipe)
        self.assertTrue({'org.own.application', 'ownexe', 'ownteam42', 'otherteam42', 'own publisher', 'previous publisher'} <= identifiers)
        recipe['packages'][1]['signature_identity'] = ['TeamIdentifier=WRONGTEAM']
        with self.assertRaises(RuntimeError): m.reviewed_identifiers(recipe)


if __name__ == '__main__':
    unittest.main()
