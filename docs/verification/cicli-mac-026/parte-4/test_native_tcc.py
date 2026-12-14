"""Synthetic window observations and TCC records. No macOS API or app operation."""
import importlib.util
from contextlib import nullcontext
import errno
import json
import os
import shutil
import subprocess
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
import sys
from unittest.mock import Mock, patch
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'mac-ssh-keychain-280'))

spec = importlib.util.spec_from_file_location('native_cycle_tcc', Path(__file__).with_name('native-cycle.py'))
m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m)


class NativeTccTests(unittest.TestCase):
    first_request = ('AUTHREQ_CTX: msgID=1.1, service=kTCCServiceDeveloperTool,\n'
                     'AUTHREQ_SUBJECT: msgID=1.1, subject=org.own.application,\n')
    first_result = 'AUTHREQ_RESULT: msgID=1.1, authValue=0,\n'
    second_request = (first_request + first_result).replace('msgID=1.1', 'msgID=2.1')

    def run_cycle(self, logs, events, gate=None):
        # The files and TCC records are generated here from synthetic inputs.
        with tempfile.TemporaryDirectory() as scratch:
            root = Path(scratch).resolve() / '.prova/proof'
            home, out = root / 'profile', root / 'out'
            bundle = home / 'Applications/Own.app'
            bundle.mkdir(parents=True)
            out.mkdir()
            (home / 'Library/Caches/ShiftAnything').mkdir(parents=True)
            for marker in (root / '.shift-owned', root / '.air-authorized', home / '.shift280-profile'):
                marker.touch()
            (home / 'synthetic-user-data.txt').write_text('synthetic user data\n')
            (root / 'repos.tsv').write_text('labplot\town/application\n')
            (root / 'labplot.tsv').write_text(''.join(
                f'{tag}\t{tag}.dmg\t1\tdigest\thttps://example.invalid/{tag}.dmg\n'
                for tag in ('old', 'new')))
            identity = {'CFBundleIdentifier': 'org.own.application'}
            (root / 'prepared-recipes.json').write_text(json.dumps({'recipes': [{
                'id': 'labplot', 'name': 'Own App', 'packages': [
                    dict(tag=tag, url='https://example.invalid/own.dmg', normalized_version=tag,
                         identity=identity, signature_identity='own') for tag in ('old', 'new')],
            }]}))

            def inspect_bundle(_root, _home, _bundle, checks, **_options):
                checks.update(identity=identity, signature_identity='own')

            def launch(*_args):
                events.append('open')
                return nullcontext(Mock(poll=Mock(return_value=None)))

            snapshots = iter(logs)
            first_query = None

            def read_log(args, _timeout):
                nonlocal first_query
                if first_query is None or events[-1] == 'open':
                    first_query = args
                else:
                    self.assertEqual(args, first_query)
                events.append('read TCC')
                return next(snapshots)

            if gate is None:
                gate = SimpleNamespace(
                    system_windows=Mock(), sleep=Mock(),
                    remaining_wait=lambda _deadline, limit: limit,
                    run=lambda args, **_: subprocess.CompletedProcess(
                        args, 0 if args[-1] == '--test' else 1,
                        'PASS synthetic observer' if args[-1] == '--test' else 'NO WINDOWS trusted=true', ''))
            common = SimpleNamespace(
                system_windows=gate.system_windows, VERIFICATION_TIMEOUT=300, remaining_wait=gate.remaining_wait,
                pids=lambda args: ['42'] if 'Contents/MacOS' in args[-1] else [], run=read_log)
            with (patch.object(sys, 'argv', ['native-cycle.py', 'labplot', str(home), str(out)]),
                  patch.dict(m.os.environ, HOME=str(home), CFFIXED_USER_HOME=str(home)),
                  patch.object(m, 'load', side_effect=[common, SimpleNamespace(inspect_bundle=inspect_bundle),
                                                      SimpleNamespace(evidence=lambda *_: ('AX', 'Project'))]),
                  patch.object(m, 'seed_downloads'), patch.object(m.time, 'sleep', side_effect=gate.sleep),
                  patch.object(m.subprocess, 'run', side_effect=gate.run),
                  patch.object(m, 'isolated_preference_launch', side_effect=launch),
                  patch.object(m, 'native_phase', side_effect=lambda _root, _id, phase, _env: events.append(phase))):
                m.main()

    def test_gatekeeper_helper_runs_before_labplot_and_app_verification_is_awaited(self):
        observer = m.load('verification_guard', Path(__file__).with_name('preliminary-open.py'))
        events = []
        clock = 0.0
        cleared = False
        ready = set()

        def lookup(args, *, timeout):
            return ['43'] if args[-1] == 'CoreServicesUIAgent' and 'open' in events else []

        def run(args, **_kwargs):
            name = Path(args[0]).name
            if args[1:] == ['--test']:
                self.assertNotIn('open', events)
                ready.add(name)
                events.append(name)
                return subprocess.CompletedProcess(args, 0, 'PASS synthetic observer', '')
            if name == 'ax' and args[1] != '43':
                return subprocess.CompletedProcess(args, 1, 'NO WINDOWS AXStatus=0 trusted=true', '')
            if name == 'window-info':
                if cleared:
                    return subprocess.CompletedProcess(args, 1, 'NO ONSCREEN WINDOW FOR PRIVATE PID 43', '')
                return subprocess.CompletedProcess(args, 0, 'CGWINDOW pid=43 onscreen=true', '')
            if name == 'verification-window':
                nodes = [{'role': 'AXStaticText', 'text': 'Verifying “Own App”…'},
                         {'role': 'AXProgressIndicator', 'text': ''},
                         {'role': 'AXButton', 'text': 'Cancel'}]
                # Starting an observer from cold leaves the transient verification
                # unreadable, as it also starts its own first-run system check.
                state = dict(owner='CoreServicesUIAgent', incomplete=not ready.issuperset({'window-info', 'verification-window'}),
                             windows=[nodes])
                return subprocess.CompletedProcess(args, 0, json.dumps(state), '')
            self.assertEqual(name, 'ax')
            return (subprocess.CompletedProcess(args, 1, 'NO WINDOWS AXStatus=0 trusted=true', '') if cleared
                    else subprocess.CompletedProcess(args, 0, '0 AXWindow', ''))

        def sleep(seconds):
            nonlocal clock, cleared
            clock += seconds
            if not cleared and 'open' in events:
                cleared = True
                events.append('verification cleared')

        gate = SimpleNamespace(system_windows=observer.system_windows, remaining_wait=observer.remaining_wait, run=run, sleep=sleep)
        with (patch.object(observer, 'pids', side_effect=lookup),
              patch.object(observer.time, 'monotonic', side_effect=lambda: clock)):
            self.run_cycle([self.first_request + self.first_result, self.second_request], events, gate=gate)
        self.assertEqual(events, ['window-info', 'verification-window', 'install', 'open',
                                  'verification cleared', 'read TCC', 'update', 'open', 'read TCC', 'remove'])

    def test_failed_observer_preflight_stops_before_install_or_app_launch(self):
        events = []

        def reject(args, **_kwargs):
            if args[-1] == 'tree':
                return subprocess.CompletedProcess(args, 1, 'NO WINDOWS AXStatus=0 trusted=true', '')
            return subprocess.CompletedProcess(args, 77, '', 'synthetic refusal')

        gate = SimpleNamespace(system_windows=Mock(), remaining_wait=lambda _deadline, limit: limit,
                               run=reject, sleep=Mock())
        with self.assertRaisesRegex(RuntimeError, 'STOP preflight of window-info failed'):
            self.run_cycle([], events, gate=gate)
        self.assertEqual(events, [])

    def test_delayed_permission_result_allows_second_opening(self):
        events = []
        self.run_cycle([self.first_request, self.first_request + self.first_result, self.second_request], events)
        self.assertEqual(events, ['install', 'open', 'read TCC', 'read TCC', 'update', 'open', 'read TCC', 'remove'])

    def test_missing_result_still_blocks_second_opening_if_request_disappears_from_reread(self):
        events = []
        with self.assertRaisesRegex(RuntimeError, 'incomplete TCC evidence'):
            self.run_cycle([self.first_request, self.second_request, self.second_request], events)
        self.assertEqual(events, ['install', 'open', 'read TCC', 'read TCC'])

    def test_permission_prompt_visible_only_on_reread_blocks_second_opening(self):
        events = []
        prompt = 'PROMPT: msgID=1.1, displayed=yes,\n'
        with self.assertRaisesRegex(RuntimeError, 'permission prompt'):
            self.run_cycle([self.first_request, self.first_request + self.first_result + prompt, self.second_request], events)
        self.assertEqual(events, ['install', 'open', 'read TCC', 'read TCC'])

    def test_native_wrapper_keeps_labplot_out_of_the_personal_inventory(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder).resolve()
            proof = root / '.prova/proof'
            proof.mkdir(parents=True)
            shutil.copyfile(Path(__file__).with_name('run-native.sh'), proof / 'run-native.sh')
            shared = Path(__file__).resolve().parents[2] / 'mac-ssh-keychain-280'
            shutil.copyfile(shared / 'permission-keys.sh', proof / 'permission-keys.sh')
            for marker in ('.shift-owned', '.air-authorized', 'preliminary-jobs.json'):
                (proof / marker).touch()
            login = root / 'login'
            (login / 'Library/Containers').mkdir(parents=True)
            audit = root / 'audit'
            stub_path = root / 'bin'
            stub_path.mkdir()
            for name, body in {
                'uname': 'echo arm64',
                'df': "printf 'header\\nfs 30 10 20\\n'",
                'security': "printf '/synthetic/login.keychain\\n'",
                'pgrep': 'exit 1',
                'ls': 'printf "%s\\n" "$@" >> "$PROOF_AUDIT"',
            }.items():
                stub = stub_path / name
                stub.write_text('#!/bin/sh\n' + body + '\n')
                stub.chmod(0o700)
            (proof / 'prepare-identity-seed.py').write_text("print('unexpected identity seed')\n")
            (proof / 'keychain-session.py').write_text(
                'import sys\nprint("guard mode", sys.argv[2]); print("cycle timeout", sys.argv[4])\n')
            env = dict(os.environ, HOME=str(login), PROOF_AUDIT=str(audit),
                       PATH=str(stub_path) + os.pathsep + os.environ['PATH'])
            env.pop('SHIFT_CYCLE_SECONDS', None)
            result = subprocess.run(['/bin/bash', str(proof / 'run-native.sh'), 'labplot'],
                                    env=env, capture_output=True, text=True, timeout=10)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertFalse(audit.exists(), audit.read_text() if audit.exists() else '')
            self.assertIn('guard mode --preferences-only', result.stdout)
            self.assertIn('cycle timeout 1800', result.stdout)
            self.assertNotIn('unexpected identity seed', result.stdout)

    def test_preference_read_retries_only_eintr_and_has_a_limit(self):
        with tempfile.TemporaryDirectory() as folder:
            preferences = Path(folder).resolve()
            byhost = preferences / 'ByHost'
            byhost.mkdir()
            scan = os.scandir

            def interrupted_once(path):
                if path == byhost and interrupt.call_count == 2:
                    raise InterruptedError(errno.EINTR, 'synthetic interruption')
                return scan(path)

            with patch.object(m.os, 'scandir', side_effect=interrupted_once) as interrupt:
                m.check_preferences('LabPlot', preferences, 'already exists')
                self.assertGreater(interrupt.call_count, 2)

            for number in (errno.EACCES, errno.EINTR):
                def reject(_path):
                    self.assertLessEqual(failing.call_count, 3)
                    raise OSError(number, 'synthetic')

                with self.subTest(errno=number), patch.object(m.os, 'scandir', side_effect=reject) as failing:
                    with self.assertRaises(OSError) as error:
                        m.check_preferences('LabPlot', preferences, 'already exists')
                    self.assertEqual(error.exception.errno, number)
                    if number == errno.EINTR:
                        self.assertGreater(failing.call_count, 1)
                    else:
                        failing.assert_called_once()

    def test_subject_only_permission_prompt_stops_even_when_another_attributed_request_is_clear(self):
        log = """AUTHREQ_ATTRIBUTION: msgID=1.1, responsible={TCCDProcess: identifier=org.own.application, },
AUTHREQ_CTX: msgID=1.1, service=kTCCServiceDeveloperTool,
AUTHREQ_SUBJECT: msgID=1.1, subject=org.own.application,
AUTHREQ_RESULT: msgID=1.1, authValue=0,
AUTHREQ_CTX: msgID=2.1, service=kTCCServiceScreenCapture,
AUTHREQ_SUBJECT: msgID=2.1, subject=org.own.application,
AUTHREQ_RESULT: msgID=2.1, authValue=1,
PROMPT: msgID=2.1, displayed=yes,
"""
        reread = Mock()
        with self.assertRaises(RuntimeError):
            m.check_tcc_evidence(log, 'org.own.application', Path('/own/private/Applications'), ['42'], 'own-open',
                                 reread=reread)
        reread.assert_not_called()


if __name__ == '__main__': unittest.main()
