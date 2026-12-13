"""macOS proof regression. Both homes and the executable are synthetic."""
import importlib.util
from pathlib import Path
import sys
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location('cycle', Path(__file__).with_name('native-cycle.py'))
cycle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cycle)


@unittest.skipUnless(sys.platform == 'darwin', 'requires macOS sandbox-exec')
class LabPlotPreferencesTests(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        root = Path(scratch.name).resolve()
        login = root / 'login'
        prefs = login / 'Library/Preferences'
        prefs.mkdir(parents=True)
        self.feedback = prefs / 'org.kde.UserFeedback.org.kde.labplot.plist'
        self.home = root / 'profile'
        self.bundle = self.home / 'Applications/LabPlot.app'
        executable = self.bundle / 'Contents/MacOS/labplot'
        executable.parent.mkdir(parents=True)
        executable.write_text('#!/bin/sh\necho started > "$HOME/started"\necho feedback > "$TEST_FEEDBACK"\n')
        executable.chmod(0o700)
        (self.home / '.shift280-profile').touch()
        self.env = {'HOME': str(self.home), 'CFFIXED_USER_HOME': str(self.home),
                    'TEST_FEEDBACK': str(self.feedback)}
        account = patch('pwd.getpwuid', return_value=SimpleNamespace(pw_dir=str(login)))
        account.start()
        self.addCleanup(account.stop)

    def test_private_write_succeeds_and_login_preference_write_is_denied(self):
        with cycle.isolated_labplot(self.home, self.bundle, self.env) as app:
            self.assertNotEqual(app.wait(timeout=10), 0)
        self.assertTrue((self.home / 'started').is_file())
        self.assertFalse(self.feedback.exists())

    def test_existing_preference_stops_before_launch(self):
        self.feedback.write_bytes(b'original')
        with self.assertRaisesRegex(RuntimeError, 'already exists'):
            with cycle.isolated_labplot(self.home, self.bundle, self.env):
                self.fail('unexpected launch')
        self.assertEqual(self.feedback.read_bytes(), b'original')
        self.assertFalse((self.home / 'started').exists())


if __name__ == '__main__':
    unittest.main()
