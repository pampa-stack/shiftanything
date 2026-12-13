"""Cold-cache regressions for the staged macOS proof commands."""
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import unittest


class ProofBytecodeTests(unittest.TestCase):
    def test_executable_helper_leaves_cold_startup_cache_empty(self):
        helper = Path(__file__).with_name('keychain-session.py').resolve()
        with tempfile.TemporaryDirectory() as cache:
            env = dict(os.environ, PYTHONPYCACHEPREFIX=cache)
            env.pop('PYTHONDONTWRITEBYTECODE', None)
            result = subprocess.run([str(helper)], env=env, capture_output=True,
                                    text=True, timeout=30)
            self.assertIn('usage: keychain-session.py', result.stderr)
            self.assertEqual(result.returncode, 1)
            self.assertEqual(list(Path(cache).iterdir()), [])

    def test_wrapper_cleanup_leaves_external_bytecode_cache_empty(self):
        helpers = Path(__file__).resolve().parent
        cycles = helpers.parent / 'cicli-mac-026'
        wrappers = (helpers / 'run-air.sh', cycles / 'run-air.sh',
                    cycles / 'parte-4/run-native.sh', cycles / 'parte-4/run-preliminary.sh')
        for wrapper in wrappers:
            with self.subTest(wrapper=wrapper), tempfile.TemporaryDirectory() as temporary:
                root = Path(temporary) / 'proof'
                profile = root / 'profile'
                profile.mkdir(parents=True)
                (profile / '.shift89-cycle').touch()
                (root / 'cleanup-paths.txt').write_text(str(profile) + '\n')
                cache = Path(temporary) / 'cache'
                cache.mkdir()
                # Exercise the actual cleanup command with a cold interpreter cache,
                # without running an app or changing any Keychain preferences.
                cleanup = re.search(r"^ *python3 [^\n]*<<'CLEANPY'\n.*?^CLEANPY$",
                                    wrapper.read_text(), re.MULTILINE | re.DOTALL)
                self.assertIsNotNone(cleanup)
                script = 'python3() { "$interpreter" -X "pycache_prefix=$cache" "$@"; }\n'
                env = dict(os.environ, root=str(root), profile=str(profile), out=str(root),
                           interpreter=sys.executable, cache=str(cache))
                subprocess.run(['/bin/bash', '-eu', '-c', script + cleanup.group()],
                               env=env, check=True, capture_output=True, timeout=30)
                self.assertFalse(profile.exists())
                self.assertEqual(list(cache.iterdir()), [])


if __name__ == "__main__":
    unittest.main()
