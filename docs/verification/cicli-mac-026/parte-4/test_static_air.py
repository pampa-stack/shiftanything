"""Synthetic metadata only: no third-party fixture and no executable app."""
import importlib.util
from pathlib import Path
import plistlib
import tempfile
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location('static_air', Path(__file__).with_name('static-air.py'))
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class StaticFilterTests(unittest.TestCase):
    def bundle(self, folder):
        bundle = folder / 'Synthetic.app'
        (bundle / 'Contents/MacOS').mkdir(parents=True)
        (bundle / 'Contents/Info.plist').write_bytes(plistlib.dumps({'CFBundleExecutable': 'synthetic'}))
        (bundle / 'Contents/MacOS/synthetic').write_bytes(b'\xca\xfe\xba\xbf')
        return bundle

    def verdict(self, args, timeout=120):
        if 'lipo' in args[0]: return 0, 'x86_64 arm64'
        if args[:2] == ['/usr/bin/codesign', '-dv']: return 0, 'TeamIdentifier=SYNTHETIC\n'
        if 'spctl' in args[0]: return 0, 'source=Notarized Developer ID\n'
        return 0, ''

    def test_nested_plain_tar_reaches_bundle_gate_and_rejects_traversal(self):
        import io
        import shutil
        import tarfile
        import zipfile
        original_command = module.command
        for unsafe in [False, True]:
            with self.subTest(unsafe=unsafe), tempfile.TemporaryDirectory() as temporary:
                root = Path(temporary)
                stream = io.BytesIO()
                with tarfile.open(fileobj=stream, mode='w') as archive:
                    info = tarfile.TarInfo('../escaped' if unsafe else 'Own.app/Contents/Info.plist')
                    body = b'own synthetic metadata'; info.size = len(body)
                    archive.addfile(info, io.BytesIO(body))
                fixture = root / 'own-fixture.zip'
                with zipfile.ZipFile(fixture, 'w') as archive:
                    archive.writestr('Own.app.tar', stream.getvalue())
                def command(args, timeout=120):
                    if args[0] == '/usr/bin/curl':
                        shutil.copy2(fixture, args[args.index('-o') + 1]); return 0, ''
                    return original_command(args, timeout)
                with patch.object(module, 'command', side_effect=command), patch.object(module, 'inspect_bundle', return_value='') as gate:
                    result = module.inspect(root, {'id': 'own', 'url': 'https://own.invalid/fixture.zip'})
                if unsafe:
                    self.assertIn('archivio non ispezionabile', result['stop'])
                    gate.assert_not_called()
                    self.assertFalse((root / 'packages/own/content-0/escaped').exists())
                else:
                    self.assertTrue(result['static_pass'])
                    self.assertEqual(gate.call_args.args[2].name, 'Own.app')
                self.assertFalse((root / 'packages/own').exists())

    def test_qt_requires_explicit_method_a_permission_and_keeps_other_gates(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            bundle = self.bundle(root)
            framework = bundle / 'Contents/Frameworks/QtCore.framework'
            framework.mkdir(parents=True)
            with patch.object(module, 'command', side_effect=self.verdict):
                self.assertIn('Qt', module.inspect_bundle(root, root, bundle, {}))
                self.assertEqual('', module.inspect_bundle(root, root, bundle, {}, allow_qt=True))
            def blocked(args, timeout=120):
                if 'bash' in args[0]: return 1, 'PERMISSION App Sandbox'
                return self.verdict(args, timeout)
            with patch.object(module, 'command', side_effect=blocked):
                self.assertIn('permessi', module.inspect_bundle(root, root, bundle, {}, allow_qt=True))

    def test_preference_import_in_fat64_main_is_recorded_without_rejecting_profile(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            bundle = self.bundle(root)
            def commands(args, timeout=120):
                if 'nm' in args[0]: return 0, ' U _CFPreferencesSetAppValue\n'
                return self.verdict(args, timeout)
            checks = {}
            with patch.object(module, 'command', side_effect=commands):
                failure = module.inspect_bundle(root, root, bundle, checks)
            self.assertEqual('', failure)
            self.assertIn('_CFPreferencesSetAppValue', checks['preferences_imports'])

    def test_swift_user_defaults_in_helper_is_not_proof_of_external_write(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            bundle = self.bundle(root)
            helper = bundle / 'Contents/Helpers/Child.app/Contents/MacOS/child'
            helper.parent.mkdir(parents=True)
            helper.write_bytes(b'\xcf\xfa\xed\xfe')
            def commands(args, timeout=120):
                if 'nm' in args[0] and args[-1] == str(helper):
                    return 0, ' U _$s10Foundation12UserDefaultsC8standardACvgZ'
                return self.verdict(args, timeout)
            checks = {}
            with patch.object(module, 'command', side_effect=commands):
                failure = module.inspect_bundle(root, root, bundle, checks)
            self.assertEqual('', failure)
            self.assertTrue(any('UserDefaults' in x for x in checks['preferences_imports']))

    def test_sandbox_entitlement_in_nested_helper_blocks_opening(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            bundle = self.bundle(root)
            (bundle / 'Contents/XPCServices/Synthetic.xpc').mkdir(parents=True)
            def commands(args, timeout=120):
                if '--entitlements' in args: return 0, '<key>com.apple.security.app-sandbox</key><true/>'
                return self.verdict(args, timeout)
            with patch.object(module, 'command', side_effect=commands):
                failure = module.inspect_bundle(root, root, bundle, {})
            self.assertIn('App Sandbox', failure)

    def test_escaped_info_is_not_read_and_no_native_tool_is_run(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            bundle = root / 'Synthetic.app'
            (bundle / 'Contents').mkdir(parents=True)
            (bundle / 'Contents/Info.plist').symlink_to(root / 'outside.plist')
            with patch.object(module, 'command') as command:
                self.assertIn('esterno', module.inspect_bundle(root, root, bundle, {}))
                command.assert_not_called()

    def test_doctype_first_info_reaches_native_gates(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            bundle = self.bundle(root)
            info = bundle / 'Contents/Info.plist'
            info.write_bytes(info.read_bytes().split(b'\n', 1)[1])
            checks = {}
            with patch.object(module, 'command', side_effect=self.verdict):
                self.assertEqual('', module.inspect_bundle(root, root, bundle, checks))
            self.assertEqual('synthetic', checks['identity']['CFBundleExecutable'])
            self.assertIn('arm64', checks['archs'].split())

    def test_malformed_info_stops_before_native_gates(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            bundle = self.bundle(root)
            info = bundle / 'Contents/Info.plist'
            for data in [b'<!DOCTYPE plist><plist><dict>', plistlib.dumps(['not a bundle dictionary'])]:
                with self.subTest(data=data), patch.object(module, 'command') as command:
                    info.write_bytes(data)
                    self.assertEqual('Info.plist illeggibile', module.inspect_bundle(root, root, bundle, {}))
                    command.assert_not_called()


if __name__ == '__main__':
    unittest.main()
