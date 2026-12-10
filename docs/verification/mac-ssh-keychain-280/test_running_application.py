"""Own synthetic process and app metadata, never real login preferences."""
import plistlib
import subprocess
import tempfile
from pathlib import Path
import unittest
from unittest.mock import patch
import system_preferences as m


class RunningApplicationTests(unittest.TestCase):
    def test_running_application_requires_same_pid_path_start_and_label(self):
        with tempfile.TemporaryDirectory() as temporary:
            app = Path(temporary) / 'Own Synthetic.app'
            executable = app / 'Contents/MacOS/Own'
            executable.parent.mkdir(parents=True)
            executable.write_bytes(b'own fixture, never executed')
            (app / 'Contents/Info.plist').write_bytes(plistlib.dumps({'CFBundleIdentifier': 'org.own.synthetic'}))
            label = 'application.org.own.synthetic.1.2'
            def run(args, **_kwargs):
                value = {'/bin/launchctl': 'PID Status Label\n42 0 ' + label + '\n',
                         '/usr/bin/pgrep': '42\n'}
                text = (str(executable) if args[-1] == 'comm=' else 'Own synthetic process start') if args[0] == '/bin/ps' else value[args[0]]
                return subprocess.CompletedProcess(args, 0, text, '')
            with patch.object(subprocess, 'run', side_effect=run):
                baseline = m.running_launchd_apps({label})
            self.assertEqual(len(baseline), 1)
            prefs = Path(temporary) / 'Preferences'
            prefs.mkdir()
            path = prefs / 'org.own.synthetic.plist'
            path.write_bytes(b'own fixture')
            record = m.loaded_preference_label(path, prefs, {label}, (), baseline)
            self.assertIsNotNone(record)
            self.assertTrue(m.application_still_running(record, baseline))
            for field, value in [(0, '43'), (1, '/other.app/Contents/MacOS/Own'), (2, 'different start'), (3, label + '.other')]:
                changed = list(record); changed[field] = value
                self.assertFalse(m.application_still_running(record, {'org.own.synthetic': (tuple(changed),)}))
            self.assertFalse(m.application_still_running(record, {}))
            self.assertIsNone(m.loaded_preference_label(path, prefs, {label}, {'org.own'}, baseline))
            sibling = prefs / 'org.own.synthetic.extra.plist'; sibling.write_bytes(b'own')
            self.assertIsNone(m.loaded_preference_label(sibling, prefs, {label}, (), baseline))
            with patch('sys.stdout') as output:
                m.launchd_notice(path, record)
            notice = output.write.call_args_list
            self.assertIn('pid=42', str(notice)); self.assertIn(str(executable), str(notice))

    def test_label_without_matching_running_process_never_authorizes_notice(self):
        label = 'application.org.own.synthetic.1.2'
        with patch.object(subprocess, 'run', return_value=subprocess.CompletedProcess([], 0, 'PID Status Label\n- 0 ' + label + '\n', '')):
            self.assertFalse(m.running_launchd_apps({label}))
        with patch.object(subprocess, 'run') as run:
            self.assertFalse(m.running_launchd_apps(set()))
            run.assert_not_called()

    def test_exact_bundle_job_requires_kernel_path_and_a_process_start(self):
        with tempfile.TemporaryDirectory() as temporary:
            app = Path(temporary)/'Own.app'; executable = app/'Contents/MacOS/Own'
            executable.parent.mkdir(parents=True); executable.write_bytes(b'own fixture')
            domain = 'org.own.synthetic'
            (app/'Contents/Info.plist').write_bytes(plistlib.dumps({'CFBundleIdentifier':domain}))
            def run(args, **_kwargs):
                if args[0] == '/bin/launchctl': text='PID Status Label\n42 0 '+domain+'\n'
                elif args[-1] == 'comm=': text=domain
                else: text='own process start'
                return subprocess.CompletedProcess(args,0,text,'')
            with patch.object(subprocess,'run',side_effect=run), patch.object(m,'kernel_process_path',return_value=str(executable)) as kernel:
                records=m.running_launchd_apps({domain})
                self.assertEqual(records[domain][0][:3],('42',str(executable),'own process start'))
                self.assertEqual(kernel.call_count,2)
                kernel.side_effect=[str(executable),'/different/path']
                self.assertFalse(m.running_launchd_apps({domain}))
                kernel.side_effect=None; kernel.return_value=''
                self.assertFalse(m.running_launchd_apps({domain}))

    def test_bundle_storage_aliases_come_only_from_exact_app_metadata(self):
        with tempfile.TemporaryDirectory() as temporary:
            app = Path(temporary) / 'Own.app'
            executable = app / 'Contents/MacOS/OwnExe'
            executable.parent.mkdir(parents=True)
            executable.write_bytes(b'own fixture never executed')
            domain = 'org.own.synthetic'
            (app / 'Contents/Info.plist').write_bytes(plistlib.dumps({
                'CFBundleIdentifier': domain, 'CFBundleName': 'Own Stats',
                'CFBundleExecutable': 'OwnExe'}))
            label = 'application.' + domain + '.1.2'
            def run(args, **_kwargs):
                if args[0] == '/bin/launchctl': text = 'PID Status Label\n42 0 ' + label + '\n'
                elif args[0] == '/usr/bin/pgrep': text = '42\n'
                elif args[-1] == 'comm=': text = str(executable)
                else: text = 'own start'
                return subprocess.CompletedProcess(args, 0, text, '')
            with patch.object(subprocess, 'run', side_effect=run):
                records = m.running_launchd_apps({label})
            self.assertEqual(set(records), {domain})
            record = records[domain][0]
            self.assertIn('Own Stats', record[4])
            self.assertIn('OwnExe', record[4])
            prefs = Path(temporary) / 'Preferences'
            prefs.mkdir()
            alias_preference = prefs / 'OwnExe.plist'
            alias_preference.touch()
            self.assertIsNone(m.loaded_preference_label(alias_preference, prefs, {label}, (), records))

    def test_running_daemon_uses_exact_label_kernel_path_and_start(self):
        with tempfile.TemporaryDirectory() as temporary:
            executable = Path(temporary)/'remindd'
            executable.write_bytes(b'own synthetic daemon, never executed')
            label = 'com.apple.remindd'
            def run(args, **_kwargs):
                if args[0] == '/bin/launchctl': text = 'PID Status Label\n42 0 '+label+'\n'
                elif args[-1] == 'comm=': text = str(executable)
                else: text = 'own daemon start'
                return subprocess.CompletedProcess(args, 0, text, '')
            with patch.object(subprocess, 'run', side_effect=run), patch.object(m, 'kernel_process_path', return_value=str(executable)) as kernel:
                baseline = m.running_launchd_apps({label})
                self.assertIn(label, baseline)
                record = baseline[label][0]
                self.assertEqual(record, ('42', str(executable), 'own daemon start', label))
                self.assertTrue(m.application_still_running(record, baseline))
                kernel.return_value = '/different/daemon'
                self.assertFalse(m.running_launchd_apps({label}))
                self.assertFalse(m.application_still_running(record, {label: (('42', str(executable), 'restarted', label),)}))

if __name__ == '__main__': unittest.main()
