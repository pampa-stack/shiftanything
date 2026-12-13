"""Synthetic AX/CG output only: never opens or answers a window."""
import importlib.util
import json
from pathlib import Path
import subprocess
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location('common', Path(__file__).with_name('preliminary-open.py'))
common = importlib.util.module_from_spec(spec)
spec.loader.exec_module(common)


def progress():
    return {'owner': 'CoreServicesUIAgent', 'incomplete': False, 'windows': [[
        {'role': 'AXWindow', 'text': '', 'subrole': 'AXDialog'},
        {'role': 'AXStaticText', 'text': 'Verifico “JASP”…', 'subrole': ''},
        {'role': 'AXProgressIndicator', 'text': '', 'subrole': ''},
        {'role': 'AXButton', 'text': 'interrompi progresso', 'subrole': ''},
        {'role': 'AXButton', 'text': '', 'subrole': 'AXCloseButton'},
        {'role': 'AXButton', 'text': '', 'subrole': 'AXMinimizeButton'},
        {'role': 'AXButton', 'text': '', 'subrole': 'AXZoomButton'},
    ]]}


class VerificationTests(unittest.TestCase):
    def run_gate(self, observation, timeout=False, observer_code=0, app_name='JASP',
                 cg_count=1, owners=('42',), cleared_ax_status=0):
        clock = [0.0]
        visible = [True]
        def result(code, text):
            return subprocess.CompletedProcess([], code, text, '')
        def run(args, **kwargs):
            self.assertIn(args[1], owners)
            if args[0].endswith('/window-info'):
                self.assertEqual(len(args), 2)
                line = f'CGWINDOW pid={args[1]} width=400 height=70 onscreen=true\n'
                return (result(0, line * cg_count) if visible[0]
                        else result(1, 'NO ONSCREEN WINDOW FOR PRIVATE PID ' + args[1]))
            if args[0].endswith('/verification-window'):
                self.assertEqual(len(args), 2)
                return result(observer_code, json.dumps(observation))
            self.assertEqual(args, ['/own/ax', args[1], 'tree'])
            return (result(0, '0 AXWindow') if visible[0]
                    else result(1, f'NO WINDOWS AXStatus={cleared_ax_status} trusted=true'))
        def sleep(_):
            clock[0] = 300.0 if timeout else 1.0
            visible[0] = timeout
        with patch.object(common, 'pids', side_effect=lambda args, **kw: owners if args[-1] == 'CoreServicesUIAgent' else []), \
             patch.object(common.subprocess, 'run', side_effect=run), \
             patch.object(common.time, 'monotonic', side_effect=lambda: clock[0]), \
             patch.object(common.time, 'sleep', side_effect=sleep):
            common.system_windows(Path('/own'), verifying_app=app_name)
        self.assertFalse(visible[0], 'the caller resumed while verification was still visible')

    def test_unavailable_or_wrong_owner_observer_stops_even_with_valid_text(self):
        for code in (1, 77):
            with self.subTest(code=code), self.assertRaisesRegex(RuntimeError, 'STOP system window'):
                self.run_gate(progress(), observer_code=code)

    def test_exception_uses_the_exact_current_app_name_for_other_apps(self):
        observed = progress()
        observed['windows'][0][1]['text'] = 'Verifico “kid3”…'
        self.run_gate(observed, app_name='kid3')
        with self.assertRaisesRegex(RuntimeError, 'STOP system window'):
            self.run_gate(observed, app_name='Scribus')

    def test_only_progress_is_a_notice_then_disappearance_allows_continuing(self):
        self.run_gate(progress())

    def test_unreadable_ax_cannot_confirm_that_verification_finished(self):
        with self.assertRaisesRegex(RuntimeError, 'STOP.*AX'):
            self.run_gate(progress(), cleared_ax_status=-25204)

    def test_second_visible_window_stops_even_if_ax_only_reports_progress(self):
        for kwargs in ({'cg_count': 2}, {'owners': ('42', '43')}):
            with self.subTest(kwargs=kwargs), self.assertRaisesRegex(RuntimeError, 'STOP.*multiple'):
                self.run_gate(progress(), **kwargs)

    def test_any_other_button_stops_without_waiting(self):
        for label in ['Apri', 'Open', 'Sposta nel Cestino', 'Consenti', '']:
            with self.subTest(label=label):
                observed = progress()
                observed['windows'][0].append({'role': 'AXButton', 'text': label, 'subrole': ''})
                with self.assertRaisesRegex(RuntimeError, 'STOP system window'):
                    self.run_gate(observed)

    def test_progress_at_the_deadline_still_stops(self):
        with self.assertRaisesRegex(RuntimeError, 'timeout after 300s'):
            self.run_gate(progress(), timeout=True)

    def test_last_process_scan_uses_only_remaining_wait_time(self):
        clock = [0.0]
        def scan(args, **kwargs):
            self.assertEqual(args[0], '/usr/bin/pgrep')
            if clock[0]:
                self.assertLessEqual(kwargs['timeout'], 0.125)
            found = not clock[0] and args[-1] == 'CoreServicesUIAgent'
            return subprocess.CompletedProcess(args, 0 if found else 1, '42' if found else '', '')
        def sleep(_):
            clock[0] = 299.875
        with patch.object(common.subprocess, 'run', side_effect=scan), \
             patch.object(common, 'system_window', return_value=True), \
             patch.object(common.time, 'monotonic', side_effect=lambda: clock[0]), \
             patch.object(common.time, 'sleep', side_effect=sleep):
            common.system_windows(Path('/own'), verifying_app='JASP')

    def transient_gate(self, mode):
        clock = [0.0]
        sleeps = []
        def result(code, text):
            return subprocess.CompletedProcess([], code, text, '')
        def run(args, **kwargs):
            unreadable = clock[0] < 0.5 or mode != 'readable'
            vanished = mode == 'vanished' and clock[0] >= 0.5
            if args[0].endswith('/window-info'):
                return (result(1, 'NO ONSCREEN WINDOW FOR PRIVATE PID 42') if vanished
                        else result(0, 'CGWINDOW pid=42 width=400 height=70 onscreen=true'))
            if args[0].endswith('/verification-window'):
                observed = progress()
                if unreadable:
                    observed['windows'] = []
                return result(0, json.dumps(observed))
            return result(1, 'NO WINDOWS trusted=true') if unreadable else result(0, '0 AXWindow')
        def sleep(seconds):
            sleeps.append(seconds)
            clock[0] += seconds
        with patch.object(common.subprocess, 'run', side_effect=run), \
             patch.object(common.time, 'monotonic', side_effect=lambda: clock[0]), \
             patch.object(common.time, 'sleep', side_effect=sleep):
            accepted = common.system_window(Path('/own'), 'CoreServicesUIAgent', '42', 'JASP')
        self.assertTrue(accepted)
        self.assertGreater(len(sleeps), 0)

    def test_cg_window_with_empty_ax_is_pending_until_complete_read(self):
        self.transient_gate('readable')

    def test_exact_verification_appearing_between_observers_needs_a_fresh_cg_read(self):
        readings = []
        def run(args, **kwargs):
            if args[0].endswith('/window-info'):
                readings.append('cg')
                if len(readings) == 1:
                    return subprocess.CompletedProcess(args, 1, 'NO ONSCREEN WINDOW FOR PRIVATE PID 42', '')
                text = 'CGWINDOW pid=42 width=400 height=70 onscreen=true'
            elif args[0].endswith('/verification-window'):
                readings.append('detail')
                text = json.dumps(progress())
            else:
                text = '0 AXWindow'
            return subprocess.CompletedProcess(args, 0, text, '')
        with patch.object(common.subprocess, 'run', side_effect=run), patch.object(common.time, 'sleep'):
            self.assertTrue(common.system_window(Path('/own'), 'CoreServicesUIAgent', '42', 'JASP'))
        self.assertEqual(readings, ['cg', 'detail', 'cg', 'detail'])

    def test_unreadable_cg_window_cannot_allow_continuing(self):
        with self.assertRaisesRegex(RuntimeError, 'STOP system window'):
            self.transient_gate('unreadable')

    def test_window_vanished_before_identification_still_stops(self):
        with self.assertRaisesRegex(RuntimeError, 'STOP system window'):
            self.transient_gate('vanished')

    def test_exact_owner_app_text_and_complete_single_window_are_required(self):
        invalid = []
        for field, value in [('owner', 'SecurityAgent'), ('incomplete', True)]:
            observed = progress(); observed[field] = value; invalid.append(observed)
        for label in ['Verifico “Other”…', 'Verifico “JASP”… Consenti', 'JASP']:
            observed = progress(); observed['windows'][0][1]['text'] = label; invalid.append(observed)
        observed = progress(); observed['windows'] *= 2; invalid.append(observed)
        observed = progress(); del observed['windows'][0][2]; invalid.append(observed)
        for observed in invalid:
            with self.subTest(observed=observed):
                self.assertFalse(common.verification_only(observed, 'JASP'))
        self.assertTrue(common.verification_only(progress(), 'JASP'))


if __name__ == '__main__':
    unittest.main()
