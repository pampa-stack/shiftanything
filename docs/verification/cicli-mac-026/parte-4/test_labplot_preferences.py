"""Synthetic app and test domains. The defaults probe exercises the macOS user service."""
import importlib.util
import os
import plistlib
import re
import subprocess
import threading
import time
import uuid
from pathlib import Path
import sys
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location('cycle', Path(__file__).with_name('native-cycle.py'))
cycle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cycle)


def proof_residues(preferences):
    domain = re.compile(r'org\.shiftanything\.(?:proof\.|Probe)[0-9a-f]{32}(?:\.[0-9a-f-]+)?\.plist', re.I)
    names = []
    for folder in (preferences, preferences / 'ByHost'):
        if folder.is_symlink():
            raise RuntimeError('Cannot inspect linked Preferences directory')
        if folder == preferences or folder.exists():
            names.extend(p.name for p in folder.iterdir() if domain.fullmatch(p.name))
    return sorted(names)


@unittest.skipUnless(sys.platform == 'darwin', 'requires macOS sandbox-exec')
class LabPlotPreferencesTests(unittest.TestCase):
    def setUp(self):
        work = Path(__file__).resolve().parents[4] / '.prova'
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
        self.env = {'HOME': str(self.home), 'CFFIXED_USER_HOME': str(self.home),
                    'TEST_FEEDBACK': str(self.feedback)}
        import pwd
        self.login_prefs = Path(pwd.getpwuid(os.getuid()).pw_dir) / 'Library/Preferences'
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

    def test_existing_main_domain_and_byhost_stop_before_launch(self):
        for name in ('org.kde.labplot.plist', 'ByHost/org.kde.labplot.test-host.plist'):
            with self.subTest(name=name):
                path = self.feedback.parent / name
                path.parent.mkdir(exist_ok=True)
                path.touch()
                with self.assertRaisesRegex(RuntimeError, 'already exists'):
                    with cycle.isolated_labplot(self.home, self.bundle, self.env):
                        self.fail('unexpected launch')
                self.assertTrue(path.is_file())
                path.unlink()

    def test_cfprefsd_denies_a_domain_write(self):
        self.assertEqual(proof_residues(self.login_prefs), [])
        domain = 'org.shiftanything.proof.' + uuid.uuid4().hex
        defaults = '/usr/bin/defaults'
        self.addCleanup(self.verify_probe_cleanup, domain)
        # cfprefsd runs as the login user, regardless of the proof's HOME.
        sandbox = cycle.labplot_sandbox_command(self.login_prefs, defaults)
        private = self.home / 'control'
        subprocess.run([*sandbox, 'write', str(private), 'proof', '-string', 'after'],
                       env=self.env, capture_output=True, timeout=10, check=True)
        self.assertEqual(plistlib.loads(private.with_suffix('.plist').read_bytes()), {'proof': 'after'})
        attempted = subprocess.run([*sandbox, 'write', domain, 'proof', '-string', 'after'],
                                   env=self.env, capture_output=True, timeout=10)
        self.assertNotEqual(attempted.returncode, 0)
        readback = subprocess.run([defaults, 'read', domain, 'proof'], env=self.env,
                                  capture_output=True, timeout=10)
        self.assertNotEqual(readback.returncode, 0)

    def verify_probe_cleanup(self, domain):
        # A broken policy still has to clean up its own UUID, then fail the test.
        target = self.login_prefs / (domain + '.plist')
        leaked = False
        deadline = time.monotonic() + 10
        while True:
            if os.path.lexists(target):
                self.assertFalse(target.is_symlink())
                values = plistlib.loads(target.read_bytes())
                self.assertIn(values, ({}, {'proof': 'after'}))
                leaked = True
                if values:
                    subprocess.run(['/usr/bin/defaults', 'delete', domain], env=self.env,
                                   capture_output=True, timeout=10, check=True)
                # defaults delete can leave a valid but empty plist on disk.
                if os.path.lexists(target):
                    self.assertFalse(target.is_symlink())
                    self.assertEqual(plistlib.loads(target.read_bytes()), {})
                    target.unlink()
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                break
            time.sleep(min(0.25, remaining))
        self.assertEqual(proof_residues(self.login_prefs), [])
        self.assertFalse(leaked, 'The daemon wrote a plist in the login preferences')

    def test_empty_plist_is_removed_but_still_fails_the_probe(self):
        self.login_prefs = self.feedback.parent  # Synthetic login.
        domain = 'org.shiftanything.proof.' + uuid.uuid4().hex
        leftover = self.login_prefs / (domain + '.plist')
        leftover.write_bytes(plistlib.dumps({}, fmt=plistlib.FMT_BINARY))
        with self.assertRaisesRegex(AssertionError, 'daemon wrote'):
            self.verify_probe_cleanup(domain)
        self.assertFalse(leftover.exists())

    def test_residue_check_recognises_both_probe_names(self):
        prefs = self.feedback.parent
        (prefs / 'ByHost').mkdir()
        first = prefs / ('org.shiftanything.Probe' + uuid.uuid4().hex + '.plist')
        second = prefs / 'ByHost' / ('org.shiftanything.proof.' + uuid.uuid4().hex + '.plist')
        for path in (first, second, prefs / 'unrelated.plist'):
            path.touch()
        self.assertEqual(set(proof_residues(prefs)), {first.name, second.name})

    def test_orphan_worker_stops_with_its_process_group(self):
        self.executable.write_text('#!/bin/sh\n/bin/sleep 30 &\necho $! > "$HOME/worker"\n')
        with cycle.isolated_labplot(self.home, self.bundle, self.env) as app:
            self.assertEqual(app.wait(timeout=5), 0)
            worker = int((self.home / 'worker').read_text())
            os.kill(worker, 0)
        with self.assertRaises(ProcessLookupError):
            os.kill(worker, 0)

    def test_late_main_domain_write_stops_the_proof(self):
        late = self.feedback.with_name('org.kde.labplot.plist')
        with self.assertRaisesRegex(RuntimeError, 'outside the profile'):
            with cycle.isolated_labplot(self.home, self.bundle, self.env) as app:
                app.wait(timeout=5)
                flush = threading.Timer(1, late.touch)
                flush.start()
                self.addCleanup(flush.join)
        self.assertTrue(late.exists())


class ReceiptTests(unittest.TestCase):
    def test_receipt_uses_the_reviewed_mac_count(self):
        folder = Path(__file__).parent
        reviewed = re.search(r'Mac(\d+)/Linux', (folder / 'README.md').read_text())
        headline = (folder / 'labplot-checks.txt').read_text().splitlines()[0]
        self.assertEqual(re.search(r'Mac(\d+)', headline)[1], reviewed[1])


if __name__ == '__main__':
    unittest.main()
