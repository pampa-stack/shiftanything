#!/usr/bin/env python3
"""Run one proof command with an unlocked, private Keychain; passwords use stdin only."""
from contextlib import contextmanager
import os
import shutil
import socket
from pathlib import Path
import secrets
import shlex
import subprocess
import sys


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
        raise ValueError("usage: keychain-session.py <profile> [--timeout seconds] -- <command> [args]")
    return Path(argv[0]), argv[2:], timeout


def main(argv):
    os.umask(0o077)
    home, command, timeout = command_options(argv)
    env = private_environment(home)
    (home / "tmp").mkdir(exist_ok=True)
    real_env = dict(os.environ)
    before = preferences(real_env)
    preference_paths(before)  # Refuse writes unless both personal values can be restored.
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
            subprocess.run(["/bin/bash", str(home.parent / "launch-probe.sh")],
                           env=env, check=True, timeout=30)
            outcome = subprocess.run(command, env=env, timeout=timeout)
            return outcome.returncode
    finally:
        if preferences(real_env) != before:
            restore_preferences(real_env, before)
            raise RuntimeError("STOP: personal preferences changed and were restored; proof aborted")
        print("PASS personal default/search preferences unchanged at exit", flush=True)


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv[1:]))
    except Exception as error:
        print(f"FAIL {error}", file=sys.stderr)
        sys.exit(1)
