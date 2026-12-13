"""Own synthetic tool output: no app opened and no personal window read."""
import importlib.util
from pathlib import Path
import subprocess
import unittest
from unittest.mock import Mock

spec = importlib.util.spec_from_file_location('open_evidence', Path(__file__).with_name('open-evidence.py'))
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)


def result(code, text):
    return subprocess.CompletedProcess([], code, text, '')


class EvidenceTests(unittest.TestCase):
    def test_native_timeout_keeps_partial_stdout_and_stderr_and_stops(self):
        import contextlib
        import io
        from unittest.mock import patch
        spec = importlib.util.spec_from_file_location('native_cycle', Path(__file__).with_name('native-cycle.py'))
        cycle = importlib.util.module_from_spec(spec); spec.loader.exec_module(cycle)
        for partial in [b'OWN PARTIAL PROGRESS\n', 'OWN PARTIAL PROGRESS\n']:
            error = subprocess.TimeoutExpired(['own-probe'], 920, output=partial, stderr=b'OWN DIAGNOSTIC\n')
            output = io.StringIO()
            with patch.object(cycle.subprocess, 'run', side_effect=error) as run, contextlib.redirect_stdout(output):
                with self.assertRaisesRegex(RuntimeError, 'STOP native phase install: timeout'):
                    cycle.native_phase(Path('/own'), 'synthetic', 'install', {})
            self.assertIn('OWN PARTIAL PROGRESS', output.getvalue())
            self.assertIn('OWN DIAGNOSTIC', output.getvalue())
            run.assert_called_once()

    def test_failed_ax_diagnostic_preserves_stdout_and_exit_status(self):
        from unittest.mock import patch
        spec = importlib.util.spec_from_file_location('preliminary', Path(__file__).with_name('preliminary-open.py'))
        preliminary = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(preliminary)
        with patch.object(preliminary.subprocess, 'run', return_value=result(1, 'NO WINDOWS trusted=true')):
            with self.assertRaises(RuntimeError) as error: preliminary.run(['/own/ax'])
        self.assertIn('NO WINDOWS trusted=true', str(error.exception))
        self.assertIn('exit=1', str(error.exception))

    def test_known_jellyfin_startup_failure_stops_before_update(self):
        spec = importlib.util.spec_from_file_location('native_cycle', Path(__file__).with_name('native-cycle.py'))
        cycle = importlib.util.module_from_spec(spec); spec.loader.exec_module(cycle)
        with self.assertRaisesRegex(RuntimeError, 'startup failed'):
            cycle.reject_known_startup_failure('jellyfin', 'AXWindow | Own server is not running from Applications. Exiting.')
        cycle.reject_known_startup_failure('jellyfin', 'AXWindow | Own server is not running; ready to configure')
        cycle.reject_known_startup_failure('other', 'AXWindow | not running from Applications. Exiting.')

    def test_system_process_without_window_is_allowed_but_cg_dialog_stops(self):
        from unittest.mock import patch
        spec = importlib.util.spec_from_file_location('preliminary', Path(__file__).with_name('preliminary-open.py'))
        common = importlib.util.module_from_spec(spec); spec.loader.exec_module(common)
        for visible in [False, True]:
            def run(args, **_kwargs):
                if args[0].endswith('/window-info'):
                    return result(0, 'CGWINDOW pid=42 width=300 height=200 onscreen=true') if visible else result(1, 'NO ONSCREEN WINDOW FOR PRIVATE PID 42')
                return result(1, 'NO WINDOWS trusted=true')
            with patch.object(common, 'pids', side_effect=lambda args, timeout: ['42'] if args[-1] == 'universalAccessAuthWarn' else []), patch.object(common.subprocess, 'run', side_effect=run):
                if visible:
                    with self.assertRaisesRegex(RuntimeError, 'system window'): common.system_windows(Path('/own'))
                else:
                    common.system_windows(Path('/own'))

    def test_unreadable_cg_system_observer_stops(self):
        from unittest.mock import patch
        spec = importlib.util.spec_from_file_location('preliminary', Path(__file__).with_name('preliminary-open.py'))
        common = importlib.util.module_from_spec(spec); spec.loader.exec_module(common)
        with patch.object(common, 'pids', return_value=['42']), patch.object(common.subprocess, 'run', return_value=result(1, 'unexpected observer failure')):
            with self.assertRaises(RuntimeError): common.system_windows(Path('/own'))

    def test_ax_window_needs_no_fallback(self):
        run = Mock(return_value=result(0, '0 AXWindow | Own synthetic window\n'))
        self.assertEqual(m.evidence(Path('/own'), '42', run)[0], 'AX window')
        self.assertEqual(run.call_count, 1)

    def test_menu_bar_without_an_app_window_cannot_pass(self):
        run = Mock(side_effect=[result(1, 'NO WINDOWS AXStatus=0 trusted=true\n'),
                               result(0, 'AXMenuBar\n'),
                               result(1, 'NO ONSCREEN WINDOW FOR PRIVATE PID 42')])
        with self.assertRaises(RuntimeError): m.evidence(Path('/own'), '42', run)
        self.assertEqual(run.call_count, 3)

    def test_menu_bar_needs_an_onscreen_window_of_the_same_private_pid(self):
        for owner in ['42', '7']:
            run = Mock(side_effect=[result(1, 'NO WINDOWS AXStatus=0 trusted=true\n'),
                                   result(0, 'AXMenuBar\n'),
                                   result(0, 'CGWINDOW pid=' + owner + ' width=300 height=200 onscreen=true\n')])
            if owner == '42':
                self.assertEqual(m.evidence(Path('/own'), '42', run)[0], 'CG onscreen window')
            else:
                with self.assertRaises(RuntimeError): m.evidence(Path('/own'), '42', run)
            self.assertEqual(run.call_count, 3)

    def test_private_onscreen_window_is_fallback_only_after_empty_ax(self):
        run = Mock(side_effect=[result(1, 'NO WINDOWS AXStatus=0 trusted=true\n'),
                               result(1, 'NO WINDOW OR MENU BAR; no content read\n'),
                               result(0, 'CGWINDOW pid=42 width=300.0 height=200.0 onscreen=true\n')])
        self.assertEqual(m.evidence(Path('/own'), '42', run)[0], 'CG onscreen window')

    def test_untrusted_or_failed_observer_never_falls_back(self):
        for output in [result(77, 'AX not trusted'), result(1, 'unexpected failure')]:
            run = Mock(return_value=output)
            with self.assertRaises(RuntimeError): m.evidence(Path('/own'), '42', run)
            self.assertEqual(run.call_count, 1)

    def test_other_pid_or_absent_window_cannot_pass(self):
        for output in [result(0, 'CGWINDOW pid=7 width=300.0 height=200.0 onscreen=true\n'), result(1, 'NO ONSCREEN WINDOW FOR PRIVATE PID 42')]:
            run = Mock(side_effect=[result(1, 'NO WINDOWS trusted=true'), result(1, 'NO WINDOW OR MENU BAR'), output])
            with self.assertRaises(RuntimeError): m.evidence(Path('/own'), '42', run)

    def test_pid_zero_cannot_query_all_windows(self):
        run = Mock()
        for pid in ['0', '-1', 'all', '42 extra']:
            with self.assertRaises(RuntimeError): m.evidence(Path('/own'), pid, run)
        run.assert_not_called()


if __name__ == '__main__': unittest.main()
