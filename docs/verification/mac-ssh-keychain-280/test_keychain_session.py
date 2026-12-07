import importlib.util
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
from types import SimpleNamespace

spec = importlib.util.spec_from_file_location('keychain_session', Path(__file__).with_name('keychain-session.py'))
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class KeychainSessionTests(unittest.TestCase):
    def test_refuses_unmarked_or_symlinked_profile(self):
        with tempfile.TemporaryDirectory() as folder:
            home = Path(folder).resolve()
            with self.assertRaises(ValueError):
                module.private_environment(home)
            (home / '.shift280-profile').touch()
            alias = home / 'alias'
            alias.symlink_to(home, target_is_directory=True)
            with self.assertRaises(ValueError):
                module.private_environment(alias)

    def test_password_is_only_in_stdin_not_arguments_or_environment(self):
        with tempfile.TemporaryDirectory() as folder:
            home = Path(folder).resolve()
            (home / '.shift280-profile').touch()
            env = module.private_environment(home)
            chain = home / 'Library/Keychains/shift-test.keychain-db'
            inputs = []
            def run(args, **kwargs):
                self.assertEqual(args[0], '/usr/bin/security')
                self.assertNotIn('synthetic-password', str(args) + str(kwargs['env']))
                if 'input' in kwargs: inputs.append(kwargs['input'])
                chain.touch()
                return SimpleNamespace(returncode=0, stdout="", stderr="")
            prefs = (f'"{chain}"'.encode(), f'"{chain}"'.encode())
            with patch.object(module.secrets, 'token_hex', return_value='synthetic-password'), patch.object(module.subprocess, 'run', side_effect=run), patch.object(module, 'preferences', return_value=prefs):
                self.assertEqual(module.configure(home, env)[0], chain)
            self.assertEqual(len(inputs), 2)
            self.assertIn('unlock-keychain -p synthetic-password', inputs[1])

    def test_refuses_reuse_of_existing_keychain(self):
        with tempfile.TemporaryDirectory() as folder:
            home = Path(folder).resolve()
            chain = home / 'Library/Keychains/shift-test.keychain-db'
            chain.parent.mkdir(parents=True)
            chain.touch()
            with patch.object(module.subprocess, 'run') as run:
                with self.assertRaises(ValueError):
                    module.configure(home, {})
                run.assert_not_called()

    def test_wrong_private_search_list_stops_before_success(self):
        with tempfile.TemporaryDirectory() as folder:
            home = Path(folder).resolve()
            chain = home / 'Library/Keychains/shift-test.keychain-db'
            def run(*args, **kwargs):
                chain.touch()
                return SimpleNamespace(returncode=0, stdout="", stderr="")
            with patch.object(module.subprocess, 'run', side_effect=run), patch.object(module, 'preferences', return_value=(b'"/personal/login"', b'"/personal/login"')):
                with self.assertRaisesRegex(RuntimeError, 'default/search'):
                    module.configure(home, {})

    def test_interactive_error_never_exposes_password(self):
        with tempfile.TemporaryDirectory() as folder:
            home = Path(folder).resolve()
            result = SimpleNamespace(returncode=1, stdout="synthetic-password", stderr="Usage: rejected")
            with patch.object(module.secrets, 'token_hex', return_value='synthetic-password'), patch.object(module.subprocess, 'run', return_value=result):
                with self.assertRaises(RuntimeError) as error:
                    module.configure(home, {})
            self.assertNotIn('synthetic-password', str(error.exception))
            self.assertIn('<redacted>', str(error.exception))

    def test_failed_independent_probe_prevents_child_launch(self):
        with tempfile.TemporaryDirectory() as folder:
            home = Path(folder).resolve()
            (home / '.shift280-profile').touch()
            prefs = (b'personal-default', b'personal-search')
            failed = SimpleNamespace(returncode=1, stdout="FAIL locked")
            with patch.object(module, 'preferences', return_value=prefs), patch.object(module, 'configure', return_value=(home / 'private-chain', 'synthetic-password')), patch.object(module.subprocess, 'run', return_value=failed) as run, patch.object(module, 'gui_unlock') as broker:
                with self.assertRaisesRegex(RuntimeError, 'Security.framework'):
                    module.main([str(home), '--', '/child-must-not-run'])
                self.assertEqual(run.call_count, 1)
                broker.assert_not_called()


if __name__ == '__main__':
    unittest.main()
