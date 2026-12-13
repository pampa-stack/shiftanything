"""Portable regressions for the Wireshark verification launch."""
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch

from test_labplot_preferences import cycle


class WiresharkPreferencesTests(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        root = Path(scratch.name).resolve()
        login = root / 'login'
        self.preferences = login / 'Library/Preferences'
        self.preferences.mkdir(parents=True)
        self.home = root / 'profile'
        self.bundle = self.home / 'Applications/Wireshark.app'
        self.executable = self.bundle / 'Contents/MacOS/Wireshark'
        self.executable.parent.mkdir(parents=True)
        self.executable.touch()
        (self.home / '.shift280-profile').touch()
        self.env = {'HOME': str(self.home), 'CFFIXED_USER_HOME': str(self.home)}
        account = patch('pwd.getpwuid', return_value=SimpleNamespace(pw_dir=str(login)))
        account.start()
        self.addCleanup(account.stop)

    def test_existing_domain_and_byhost_stop_before_spawn(self):
        for name in ('org.wireshark.Wireshark.plist', 'ByHost/org.wireshark.Wireshark.test-host.plist'):
            with self.subTest(name=name), patch.object(cycle.subprocess, 'Popen') as spawn:
                path = self.preferences / name
                path.parent.mkdir(exist_ok=True)
                path.write_bytes(b'original')
                with self.assertRaisesRegex(RuntimeError, 'already exists'):
                    with cycle.isolated_preference_launch('wireshark', self.home, self.bundle, self.env):
                        self.fail('unexpected launch')
                spawn.assert_not_called()
                self.assertEqual(path.read_bytes(), b'original')
                path.unlink()

    def test_launch_uses_shared_sandbox_and_reports_external_residue(self):
        residue = self.preferences / 'org.wireshark.Wireshark.plist'
        with patch.object(cycle.subprocess, 'Popen') as spawn, patch.object(cycle, 'stop_preference_proof_group') as stop:
            with self.assertRaisesRegex(RuntimeError, 'outside the profile'):
                with cycle.isolated_preference_launch('wireshark', self.home, self.bundle, self.env):
                    residue.touch()

        command, = spawn.call_args.args
        self.assertEqual(command, cycle.preference_sandbox_command(self.preferences, self.executable))
        self.assertTrue(spawn.call_args.kwargs['start_new_session'])
        stop.assert_called_once_with(spawn.return_value)
        self.assertTrue(residue.is_file())


if __name__ == '__main__':
    unittest.main()
