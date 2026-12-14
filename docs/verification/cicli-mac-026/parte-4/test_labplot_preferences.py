"""macOS proof tests. All writable fixtures belong to private worktree homes."""
import importlib.util
import os
import json
import re
import subprocess
import threading
import uuid
from pathlib import Path
import sys
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'mac-ssh-keychain-280'))

spec = importlib.util.spec_from_file_location('cycle', Path(__file__).with_name('native-cycle.py'))
cycle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cycle)


def setUpModule():
    if sys.platform != 'darwin':
        raise RuntimeError('LabPlot proof requires macOS; no proof was run')


class LabPlotPreferencesTests(unittest.TestCase):
    def setUp(self):
        work = Path(__file__).resolve().parents[4] / '.prova'
        if work.is_symlink():
            raise RuntimeError('Test scratch directory must be inside the worktree')
        work.mkdir(exist_ok=True)
        scratch = tempfile.TemporaryDirectory(dir=work)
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
        self.executable = executable
        (self.home / '.shift280-profile').touch()
        self.env = {'HOME': str(self.home), 'CFFIXED_USER_HOME': str(self.home), 'TMPDIR': str(self.home),
                    'TEST_FEEDBACK': str(self.feedback)}
        account = patch('pwd.getpwuid', return_value=SimpleNamespace(pw_dir=str(login)))
        account.start()
        self.addCleanup(account.stop)

    def test_private_write_succeeds_and_login_preference_write_is_denied(self):
        with cycle.isolated_preference_launch('labplot', self.home, self.bundle, self.env) as app:
            self.assertNotEqual(app.wait(timeout=10), 0)
        self.assertTrue((self.home / 'started').is_file())
        self.assertFalse(self.feedback.exists())

    def test_existing_preference_stops_before_launch(self):
        self.feedback.write_bytes(b'original')
        with self.assertRaisesRegex(RuntimeError, 'already exists'):
            with cycle.isolated_preference_launch('labplot', self.home, self.bundle, self.env):
                self.fail('unexpected launch')
        self.assertEqual(self.feedback.read_bytes(), b'original')
        self.assertFalse((self.home / 'started').exists())

    def test_existing_main_domain_and_byhost_stop_before_launch(self):
        for name in ('org.kde.labplot.plist', 'ByHost/org.kde.labplot.test-host.plist'):
            with self.subTest(name=name):
                path = self.feedback.parent / name
                path.parent.mkdir(exist_ok=True)
                path.touch()
                with self.assertRaisesRegex(RuntimeError, 'already exists'):
                    with cycle.isolated_preference_launch('labplot', self.home, self.bundle, self.env):
                        self.fail('unexpected launch')
                self.assertTrue(path.is_file())
                path.unlink()

    def test_sandbox_denies_unrestricted_preference_writes(self):
        # Ask the kernel about this process's policy. No CFPreferences write is issued,
        # even if the policy is missing or accidentally allows the operation.
        query = """import ctypes, os
check = ctypes.CDLL('/usr/lib/libsandbox.1.dylib').sandbox_check
check.argtypes = (ctypes.c_int, ctypes.c_char_p, ctypes.c_int)
print(check(os.getpid(), b'user-preference-write', 0))
"""
        command = cycle.preference_sandbox_command(self.feedback.parent, '/usr/bin/python3')
        result = subprocess.run([*command, '-I', '-B', '-S', '-c', query], env=self.env,
                                cwd=self.home, capture_output=True, timeout=10, check=True)
        self.assertEqual(result.stdout.strip(), b'1')

    def test_residue_check_reports_empty_probe_plist_and_dangling_link(self):
        prefs = self.feedback.parent
        byhost = prefs / 'ByHost'
        byhost.mkdir()
        empty = prefs / ('org.shiftanything.Probe' + uuid.uuid4().hex + '.plist')
        link = byhost / ('org.shiftanything.proof.' + uuid.uuid4().hex + '.plist')
        empty.touch()
        with self.assertRaisesRegex(RuntimeError, 'probe residue'):
            cycle.check_preferences('LabPlot', prefs, 'during check')
        self.assertTrue(empty.is_file())
        empty.rename(prefs / 'unrelated.plist')
        link.symlink_to(self.home / 'absent')
        with self.assertRaisesRegex(RuntimeError, 'probe residue'):
            cycle.check_preferences('LabPlot', prefs, 'during check')
        self.assertTrue(link.is_symlink())

    def test_startup_error_and_external_residue_are_both_reported(self):
        with self.assertRaisesRegex(RuntimeError, 'outside the profile.*startup failed'):
            with cycle.isolated_preference_launch('labplot', self.home, self.bundle, self.env):
                self.feedback.touch()
                raise RuntimeError('startup failed')
        self.assertTrue(self.feedback.exists())

    def test_orphan_worker_stops_with_its_process_group(self):
        self.executable.write_text('#!/bin/sh\n/bin/sleep 30 &\necho $! > "$HOME/worker"\n')
        with cycle.isolated_preference_launch('labplot', self.home, self.bundle, self.env) as app:
            self.assertEqual(app.wait(timeout=5), 0)
            worker = int((self.home / 'worker').read_text())
            os.kill(worker, 0)
        with self.assertRaises(ProcessLookupError):
            os.kill(worker, 0)

    def test_late_main_domain_write_stops_the_proof(self):
        late = self.feedback.with_name('org.kde.labplot.plist')
        with self.assertRaisesRegex(RuntimeError, 'outside the profile'):
            with cycle.isolated_preference_launch('labplot', self.home, self.bundle, self.env) as app:
                app.wait(timeout=5)
                flush = threading.Timer(1, late.touch)
                flush.start()
                self.addCleanup(flush.join)
        self.assertTrue(late.exists())

    def test_non_macos_cannot_report_a_successful_proof(self):
        run = """import runpy, sys, unittest
sys.platform = 'linux'
sys.argv = sys.argv[1:]
runpy.run_path(sys.argv[0], run_name='__main__')
"""
        result = subprocess.run([sys.executable, '-I', '-B', '-S', '-c', run, str(Path(__file__).resolve()),
                                 'ReceiptTests.test_receipt_uses_the_reviewed_mac_count'],
                                env=self.env, cwd=self.home, capture_output=True, text=True, timeout=10)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('no proof was run', result.stderr)
        self.assertIn('Ran 0 tests', result.stderr)

    def test_optimized_python_stops_before_profile_setup(self):
        script = Path(__file__).resolve().with_name('native-cycle.py')
        result = subprocess.run([sys.executable, '-I', '-B', '-S', '-O', str(script)],
                                env=self.env, cwd=self.home, capture_output=True, text=True, timeout=10)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('requires enabled assertions', result.stdout)


class ReceiptTests(unittest.TestCase):
    def test_receipt_uses_the_reviewed_mac_count(self):
        folder = Path(__file__).parent
        baseline = json.loads((folder / 'ever-verified.json').read_text())['current_main_mac']
        additions = set()
        for path in folder.glob('*-recursive-native-pass.txt'):
            app = path.name.split('-recursive-native-pass.txt')[0]
            self.assertIn(f'PASS NATIVE CYCLE {app},', path.read_text())
            additions.add(app)
        self.assertNotIn('labplot', additions)
        expected = baseline + len(additions)
        reviewed = re.search(r'Mac(\d+)/Linux', (folder / 'README.md').read_text())
        headline = (folder / 'labplot-checks.txt').read_text().splitlines()[0]
        self.assertEqual(int(re.search(r'Mac(\d+)', headline)[1]), expected)
        self.assertEqual(int(reviewed[1]), expected)


if __name__ == '__main__':
    unittest.main()
