#!/usr/bin/python3 -B
"""Run one proof command with an unlocked, private Keychain; passwords use stdin only."""
import sys

if __name__ == "__main__":
    sys.dont_write_bytecode = True

from contextlib import contextmanager
import os
import plistlib
import pwd
import re
import signal
import shutil
import socket
from pathlib import Path
import secrets
import shlex
import subprocess
import time
from system_preferences import (system_preference_name, loaded_launchd_labels,
                                loaded_preference_label, launchd_notice,
                                running_launchd_apps, application_still_running, retry_interrupted)


def preference_domain_snapshot(root, *, include_byhost=True):
    """Names and lstat metadata only; never read a personal preference value."""
    result = {}
    if not root.exists() and not root.is_symlink():
        return result
    if root.is_symlink() or not root.is_dir():
        raise RuntimeError(f"STOP: cannot monitor preference directory {root}")
    with os.scandir(root) as entries:
        for entry in entries:
            path = root / entry.name
            if entry.is_symlink():
                raise RuntimeError(f"STOP: cannot monitor symlinked preference domain {path}")
            if entry.is_dir(follow_symlinks=False):
                if include_byhost and entry.name == 'ByHost':
                    result.update(preference_domain_snapshot(path, include_byhost=False))
                continue
            value = entry.stat(follow_symlinks=False)
            result[str(path)] = (value.st_dev, value.st_ino, value.st_mode,
                                 value.st_size, value.st_mtime_ns, value.st_ctime_ns)
    return result


def stop_profile_apps(home, sig):
    # LaunchServices apps are outside the proof shell's process group. Match only
    # executable paths in this unique private Applications directory, never names.
    result = subprocess.run(['/usr/bin/pgrep', '-f', '^' + re.escape(str(home / 'Applications')) + '/'],
                            capture_output=True, text=True, timeout=5)
    if result.returncode not in (0, 1):
        raise RuntimeError('STOP: cannot enumerate private app processes')
    for pid in result.stdout.split():
        try:
            os.kill(int(pid), sig)
        except ProcessLookupError:
            pass


def stop_proof(child, home):
    for sig in (signal.SIGTERM, signal.SIGKILL):
        try:
            os.killpg(child.pid, sig)
        except ProcessLookupError:
            pass
        stop_profile_apps(home, sig)
        if sig == signal.SIGTERM:
            try:
                child.wait(timeout=0.5)
            except subprocess.TimeoutExpired:
                pass
    child.wait(timeout=5)


def profile_app_domains(home):
    """Only bundle identities from private installed apps and nested helpers."""
    domains = set()
    if home is None:
        return domains
    applications = home / 'Applications'
    for parent, dirs, files in os.walk(applications, followlinks=False):
        dirs[:] = [name for name in dirs if not (Path(parent) / name).is_symlink()]
        if Path(parent).name != 'Contents' or 'Info.plist' not in files:
            continue
        info = Path(parent) / 'Info.plist'
        if info.is_symlink() or not info.resolve().is_relative_to(applications.resolve()):
            raise RuntimeError(f'STOP: private bundle identity is outside Applications: {info}')
        try:
            if info.stat().st_size > 1024 * 1024:
                raise RuntimeError(f'STOP: private bundle identity exceeds budget: {info}')
            identity = plistlib.loads(info.read_bytes()).get('CFBundleIdentifier')
        except plistlib.InvalidFileException:
            # An installer may still be copying it. The static gate must succeed
            # before any app opens; no app is run from an incomplete bundle.
            continue
        if isinstance(identity, str) and re.fullmatch(r'[A-Za-z0-9][A-Za-z0-9_.-]{0,254}', identity):
            domains.add(identity)
    return domains


def profile_app_identifiers(home, signature_cache):
    """Private bundle metadata/signing identity only; never third-party source."""
    identities = set()
    applications = home / 'Applications'
    bundles = {}
    for parent, dirs, files in os.walk(applications, followlinks=False):
        dirs[:] = [name for name in dirs if not (Path(parent) / name).is_symlink()]
        if Path(parent).name != 'Contents' or 'Info.plist' not in files:
            continue
        info = Path(parent) / 'Info.plist'
        if info.is_symlink() or not info.resolve().is_relative_to(applications.resolve()):
            raise RuntimeError('STOP private identifier metadata escaped Applications')
        if info.stat().st_size > 1024 * 1024:
            raise RuntimeError('STOP private identifier metadata exceeds budget')
        try:
            value = plistlib.loads(info.read_bytes())
        except plistlib.InvalidFileException:
            continue  # Still copying; the static gate remains mandatory before open.
        bundle = Path(parent).parent
        stamp = (str(info), info.stat().st_ino, info.stat().st_mtime_ns)
        bundles[bundle] = (value, stamp)
    for bundle, (value, stamp) in bundles.items():
        main = applications / bundle.relative_to(applications).parts[0]
        if main not in bundles:
            continue  # Main metadata still copying; seed already guards both versions.
        main_id = bundles[main][0].get('CFBundleIdentifier')
        if not isinstance(main_id, str) or not re.fullmatch(r'[A-Za-z0-9][A-Za-z0-9_-]*(?:\.[A-Za-z0-9_-]+){2,}', main_id):
            raise RuntimeError('STOP invalid main bundle domain metadata')
        domain = '.'.join(main_id.split('.')[:2]).casefold() + '.'
        bundle_id = value.get('CFBundleIdentifier')
        names = {value[key] for key in ('CFBundleIdentifier', 'CFBundleName', 'CFBundleExecutable')
                 if isinstance(value.get(key), str) and value[key].strip()}
        if bundle != main and (not isinstance(bundle_id, str) or not bundle_id.casefold().startswith(domain)):
            report = ('excluded', *stamp, main_id)
            if report not in signature_cache:
                print('APP IDENTIFIERS DISCARDED', sorted(names),
                      'bundle=' + str(bundle.relative_to(applications)),
                      'reason=third-party domain outside ' + domain, flush=True)
                signature_cache[report] = set()
            continue
        identities.update(names)
        if stamp not in signature_cache:
            result = subprocess.run(['/usr/bin/codesign', '-dv', '--verbose=4', str(bundle)],
                                    capture_output=True, text=True, timeout=15)
            if result.returncode:
                continue  # Partial install; no cache, retry metadata next sample.
            signing = set()
            for line in (result.stdout + result.stderr).splitlines():
                if line.startswith('TeamIdentifier=') and line != 'TeamIdentifier=not set':
                    signing.add(line.split('=', 1)[1])
                match = re.fullmatch(r'Authority=Developer ID Application: (.+) \([A-Z0-9]+\)', line)
                if match:
                    signing.add(match.group(1))
            signature_cache[stamp] = signing
        identities.update(signature_cache[stamp])
    return identities


class PreferenceGuard:
    def __init__(self, root, home=None, *, inspect_launchd=True):
        self.root = root
        self.home = home
        self.known_app_domains = set()
        self.launchd_labels = loaded_launchd_labels() if inspect_launchd else frozenset()
        self.launchd_apps = running_launchd_apps(self.launchd_labels) if inspect_launchd else {}
        self.before = self.snapshot()

    def snapshot(self):
        try:
            return retry_interrupted(preference_domain_snapshot, self.root)
        except OSError as error:
            raise RuntimeError(f'STOP: cannot monitor preference domains in {self.root}: {error}') from error

    def check(self):
        self.known_app_domains.update(profile_app_domains(self.home))
        after = self.snapshot()
        changed = sorted(path for path in self.before.keys() | after.keys()
                         if self.before.get(path) != after.get(path))
        existing_system = [path for path in changed if path in self.before and path in after
                           and system_preference_name(Path(path).name)]
        domains = self.known_app_domains
        blocked = []
        for path in changed:
            name = Path(path).name.removesuffix('.plist')
            owned = any(name == domain or name.startswith(domain + '.') for domain in domains)
            if path in existing_system and not owned:
                print('NOTICE existing system preference metadata: ' + path, flush=True)
                self.before[path] = after[path]
            elif path in self.before and path in after and (label := loaded_preference_label(
                    Path(path), self.root, self.launchd_labels, domains, self.launchd_apps)):
                current_labels = loaded_launchd_labels()
                if ((isinstance(label, str) and label in current_labels) or
                        (isinstance(label, tuple) and application_still_running(
                            label, running_launchd_apps(current_labels)))):
                    launchd_notice(Path(path), label)
                    self.before[path] = after[path]
                else:
                    blocked.append(path)
            else:
                blocked.append(path)
        if blocked:
            raise RuntimeError('STOP: preference domains outside profile:\n' + '\n'.join(blocked))

    def run(self, command, env, timeout, home):
        self.check()
        with subprocess.Popen(command, env=env, start_new_session=True) as child:
            deadline = time.monotonic() + timeout
            try:
                while True:
                    self.check()
                    remaining = deadline - time.monotonic()
                    if remaining <= 0:
                        raise subprocess.TimeoutExpired(command, timeout)
                    try:
                        status = child.wait(timeout=min(0.1, remaining))
                    except subprocess.TimeoutExpired:
                        continue
                    self.check()  # A short child must not escape the last sample.
                    return subprocess.CompletedProcess(command, status)
            except BaseException:
                stop_proof(child, home)
                raise


class CleanupPreferenceGuard(PreferenceGuard):
    """Explicit cycle mode. Default PreferenceGuard remains fail-on-new-entry."""
    def __init__(self, login_home, home):
        from new_entry_cleanup import NewEntryCleanup
        self.cleanup = NewEntryCleanup(login_home, home, profile_app_domains)

    def check(self):
        self.cleanup.check()

    def finish(self, real_env, home):
        # Stop detached LaunchServices processes before touching any new entry.
        stop_profile_apps(home, signal.SIGTERM)
        stop_profile_apps(home, signal.SIGKILL)
        alive = subprocess.run(['/usr/bin/pgrep', '-f', '^' + re.escape(str(home / 'Applications')) + '/'],
                               capture_output=True, text=True, timeout=5)
        if alive.returncode != 1:
            raise RuntimeError('STOP private apps still present or cannot be enumerated before cleanup')
        self.cleanup.finish(real_env)


class IdentityPreferenceGuard(CleanupPreferenceGuard):
    """Explicit MAIN identifier policy; default strict/cleanup modes stay intact."""
    def __init__(self, login_home, home, seed):
        from identity_entry_guard import IdentityEntryGuard, read_identity_seed
        from tcc_permissions import TccPermissions
        cache = {}
        self.tcc_reader = TccPermissions(login_home, home)
        self.tcc_reader.observe_processes()
        self.cleanup = IdentityEntryGuard(login_home, home, read_identity_seed(seed, home),
                                          lambda profile: profile_app_identifiers(profile, cache),
                                          tcc_clear=self.tcc_reader)

    def check(self):
        self.tcc_reader.observe_processes()
        super().check()


def private_environment(home):
    home = Path(home)
    if not home.is_absolute() or home.is_symlink() or home.resolve() != home:
        raise ValueError("profile must be an absolute directory without symlinks")
    if not home.is_dir() or not (home / ".shift280-profile").is_file():
        raise ValueError("profile marker is missing")
    return {"HOME": str(home), "CFFIXED_USER_HOME": str(home),
            "TMPDIR": str(home / "tmp"), "PATH": "/usr/bin:/bin:/usr/sbin:/sbin"}


def preferences(env):
    commands = ("default-keychain", "list-keychains")
    return tuple(subprocess.check_output(["/usr/bin/security", command, "-d", "user"],
                 env=env, stderr=subprocess.PIPE, timeout=15)
                 for command in commands)


def preference_paths(snapshot):
    default, search = (shlex.split(value.decode()) for value in snapshot)
    if len(default) != 1 or not search or any(not Path(path).is_absolute() for path in default + search):
        raise RuntimeError("STOP: personal preferences cannot be safely restored")
    return default, search


def restore_preferences(env, snapshot):
    default, search = preference_paths(snapshot)
    for operation, paths in zip(("default-keychain", "list-keychains"), (default, search)):
        subprocess.run(["/usr/bin/security", operation, "-d", "user", "-s", *paths],
                       env=env, capture_output=True, check=True, timeout=15)
    if preferences(env) != snapshot:
        raise RuntimeError("STOP: restoring personal Keychain preferences did not verify")


def configure(home, env):
    chain = home / "Library/Keychains/shift-test.keychain-db"
    chain.parent.mkdir(parents=True, exist_ok=True)
    (home / "Library/Preferences").mkdir(parents=True, exist_ok=True)
    if chain.exists():
        raise ValueError("refuse to reuse a Keychain")
    password = secrets.token_hex(32)
    quoted = shlex.quote(str(chain))
    commands = [f"create-keychain -p {password} {quoted}",
                f"unlock-keychain -p {password} {quoted}"]
    for index, command in enumerate(commands):
        result = subprocess.run(["/usr/bin/security", "-i"], input=command + "\n",
                                env=env, capture_output=True, text=True, timeout=30)
        # Never retain or print an interactive stream that can echo a rejected command.
        diagnostic = (result.stdout + result.stderr).replace(password, "<redacted>")
        result.stdout = result.stderr = ""
        if result.returncode or "SecKeychain" in diagnostic or "unknown command" in diagnostic or "Usage:" in diagnostic:
            raise RuntimeError(f"private Keychain step {index + 1} failed (interactive output <redacted>)")
    commands.clear()
    if not chain.is_file():
        raise RuntimeError("private Keychain file was not created")
    for index, operation in enumerate(("default-keychain", "list-keychains")):
        subprocess.run(["/usr/bin/security", operation, "-d", "user", "-s", str(chain)],
                       env=env, capture_output=True, check=True, timeout=15)
        if shlex.split(preferences(env)[index].decode()) != [str(chain)]:
            raise RuntimeError("private default/search write did not persist in the profile")
    defaults, search = preferences(env)
    if shlex.split(defaults.decode()) != [str(chain)] or shlex.split(search.decode()) != [str(chain)]:
        raise RuntimeError("private default/search list is not exactly the proof Keychain")
    return chain, password


@contextmanager
def gui_unlock(home, env, password):
    bundle = home / "KeychainBroker.app"
    executable = bundle / "Contents/MacOS/keychain-broker"
    executable.parent.mkdir(parents=True)
    shutil.copyfile(home.parent / "keychain-broker", executable)
    executable.chmod(0o700)
    import plistlib
    (bundle / "Contents/Info.plist").write_bytes(plistlib.dumps({
        "CFBundleExecutable": "keychain-broker", "CFBundlePackageType": "APPL",
        "CFBundleIdentifier": "test.shiftanything.keychain280.broker",
        "CFBundleName": "KeychainBroker", "LSBackgroundOnly": True}))
    subprocess.run(["/usr/bin/codesign", "--force", "--sign", "-", str(bundle)],
                   capture_output=True, check=True, timeout=15)
    endpoint = home / "k.sock"
    with socket.socket(socket.AF_UNIX) as server:
        server.bind(str(endpoint))
        endpoint.chmod(0o600)
        server.listen(1)
        server.settimeout(15)
        subprocess.run(["/usr/bin/open", "-n", "-g", "--env", f"HOME={home}",
                        "--env", f"CFFIXED_USER_HOME={home}", str(bundle),
                        "--args", str(endpoint)], env=env, check=True, timeout=15)
        connection, _ = server.accept()
        with connection:
            connection.settimeout(15)
            connection.sendall(password.encode("ascii"))
            password = None
            with connection.makefile("rb") as response_stream:
                response = response_stream.readline(256)
            if response != b"PASS GUI private Keychain unlocked\n":
                raise RuntimeError("GUI private-Keychain broker did not confirm unlock")
            print(response.decode().strip(), flush=True)
            yield


def command_options(argv):
    timeout = 300
    if argv[1:2] == ["--timeout"]:
        try:
            timeout = int(argv[2])
        except (ValueError, IndexError):
            raise ValueError("command timeout must be an integer from 1 to 1800 seconds") from None
        argv = [argv[0], *argv[3:]]
    if not 1 <= timeout <= 1800:
        raise ValueError("command timeout must be from 1 to 1800 seconds")
    if len(argv) < 3 or argv[1] != "--":
        raise ValueError("usage: keychain-session.py <profile> [--preferences-only] [--timeout seconds] -- <command> [args]")
    return Path(argv[0]), argv[2:], timeout


def main(argv):
    os.umask(0o077)
    identity_seed = None
    if argv[1:2] == ['--identity-guard']:
        if len(argv) < 3:
            raise ValueError('identity guard requires an owned metadata seed path')
        identity_seed = Path(argv[2])
        argv = [argv[0], *argv[3:]]
    preferences_only = argv[1:2] == ['--preferences-only']
    if preferences_only:
        if identity_seed is not None or argv[2:3] in (['--identity-guard'], ['--cleanup-new-entries']):
            raise ValueError('preference-only and entry inventory modes are distinct')
        argv = [argv[0], *argv[2:]]
    cleanup_new = argv[1:2] == ['--cleanup-new-entries']
    if identity_seed is not None and cleanup_new:
        raise ValueError('identity guard and legacy cleanup are distinct explicit modes')
    if cleanup_new:
        argv = [argv[0], *argv[2:]]
    home, command, timeout = command_options(argv)
    env = private_environment(home)
    (home / "tmp").mkdir(exist_ok=True)
    real_env = dict(os.environ)
    before = preferences(real_env)
    preference_paths(before)  # Refuse writes unless both personal values can be restored.
    # The login home comes from the account database, not the proof's HOME override.
    login_home = Path(pwd.getpwuid(os.getuid()).pw_dir)
    if preferences_only and retry_interrupted((login_home / 'Library').is_symlink):
        raise RuntimeError('STOP: cannot monitor Preferences under a linked Library')
    guard = (IdentityPreferenceGuard(login_home, home, identity_seed) if identity_seed is not None else
             CleanupPreferenceGuard(login_home, home) if cleanup_new else
             PreferenceGuard(login_home / 'Library/Preferences', home, inspect_launchd=not preferences_only))
    try:
        chain, password = configure(home, env)
        if preferences(real_env) != before:
            raise RuntimeError("STOP: personal Keychain preferences changed")
        print("PASS private default/search list; personal preferences unchanged", flush=True)
        # A separate Security.framework process must see the same unlocked Keychain.
        probe = home.parent / "keychain-probe"
        result = subprocess.run([str(probe), str(chain)], env=env, capture_output=True,
                                text=True, timeout=15)
        if result.returncode:
            raise RuntimeError("STOP: Security.framework did not confirm the private unlocked Keychain: " + result.stdout.strip())
        print(result.stdout.strip(), flush=True)
        with gui_unlock(home, env, password):
            password = None
            guard.run(["/bin/bash", str(home.parent / "launch-probe.sh")],
                      env, 30, home).check_returncode()
            outcome = guard.run(command, env, timeout, home)
            return outcome.returncode
    finally:
        try:
            try:
                if cleanup_new or identity_seed is not None:
                    guard.finish(real_env, home)
                else:
                    guard.check()
            except BaseException:
                stop_profile_apps(home, signal.SIGTERM)
                stop_profile_apps(home, signal.SIGKILL)
                raise
        finally:
            if preferences(real_env) != before:
                restore_preferences(real_env, before)
                raise RuntimeError("STOP: personal preferences changed and were restored; proof aborted")
            print("PASS personal default/search preferences unchanged at exit", flush=True)


def cli(argv):
    try:
        return main(argv)
    except Exception as error:
        print(f"FAIL {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(cli(sys.argv[1:]))
