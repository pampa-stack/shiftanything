#!/usr/bin/env python3
"""Own Air proof: old install/open, normal update, new open, native remove."""
import datetime
import errno as errno_names
from contextlib import contextmanager
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import signal
import shutil
import subprocess
import sys
import time


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def reject_known_startup_failure(app_id, state):
    """A visible window alone does not prove a running application."""
    text = state.casefold()
    if (app_id == 'jellyfin' and 'not running from' in text
            and 'applications' in text and 'exiting' in text):
        raise RuntimeError('STOP Jellyfin cannot run from private Applications; startup failed')


PROBE_PLIST = re.compile(r'org\.shiftanything\.(?:proof\.|Probe)[0-9a-f]{32}(?:\.[0-9a-f-]+)?\.plist', re.I)


PREFERENCE_PROOFS = {
    'labplot': ('LabPlot', 'LabPlot.app', 'labplot'),
    'wireshark': ('Wireshark', 'Wireshark.app', 'Wireshark'),
}


def check_preferences(app_name, preferences, reason):
    from system_preferences import retry_interrupted
    retry_interrupted(scan_preference_names, app_name, preferences, reason)


def scan_preference_names(app_name, preferences, reason):
    # Inspect entry names only. ByHost may be absent in a new account.
    for folder in (preferences, preferences / 'ByHost'):
        if folder.is_symlink():
            raise RuntimeError('STOP cannot inspect linked Preferences directory')
        try:
            with os.scandir(folder) as entries:
                for entry in entries:
                    if app_name.casefold() in entry.name.casefold():
                        raise RuntimeError(f'STOP {app_name} preference {reason}')
                    if PROBE_PLIST.fullmatch(entry.name):
                        raise RuntimeError('STOP preference probe residue ' + reason)
        except FileNotFoundError:
            if folder == preferences:
                raise


def proof_group_pids(group):
    """PIDs now in the process group, read with ps. Empty if ps cannot say."""
    try:
        out = subprocess.run(['/bin/ps', '-axo', 'pid=,pgid='], capture_output=True,
                             text=True, timeout=10, check=True).stdout
    except (OSError, subprocess.SubprocessError):
        return set()
    pids = set()
    for line in out.splitlines():
        fields = line.split()
        if len(fields) == 2 and fields[1] == str(group):
            pids.add(int(fields[0]))
    return pids


def recorded_pids_alive(pids):
    """Check each recorded PID alone: killpg's EPERM does not say which member refused."""
    for pid in pids:
        try:
            os.kill(pid, 0)
        except ProcessLookupError:
            continue
        except PermissionError:
            continue  # Alive but not ours (reused PID, other user): not a proof process.
        return True
    return False


# Command names macOS itself starts on behalf of an app (LaunchServices and friends).
KNOWN_SYSTEM_HELPERS = {'lsd', 'lsboxd', 'coreservicesd', 'launchservicesd', 'iconservicesagent'}


def group_members(group):
    """Live members of the group, read with ps -g. Command name only, never a path."""
    try:
        out = subprocess.run(['/bin/ps', '-g', str(group), '-o', 'pid=,ppid=,pgid=,uid=,comm='],
                             capture_output=True, text=True, timeout=10).stdout
    except (OSError, subprocess.SubprocessError):
        return None
    members = []
    for line in out.splitlines():
        fields = line.split(None, 4)
        if len(fields) == 5 and fields[0].isdigit():
            members.append({'pid': fields[0], 'ppid': fields[1], 'pgid': fields[2],
                            'uid': fields[3], 'comm': os.path.basename(fields[4].strip())})
    return members


def survivors_report(group, error):
    """One line for the receipt: the exact errno and who is alive in the group."""
    code = 'none'
    if error is not None and error.errno is not None:
        code = f'{errno_names.errorcode.get(error.errno, "unknown")} ({error.errno})'
    members = group_members(group)
    if members is None:
        return f'errno {code}; ps could not list group {group}'
    if not members:
        return f'errno {code}; ps lists no live process in group {group}'
    listing = '; '.join(f"pid {m['pid']} ppid {m['ppid']} pgid {m['pgid']} uid {m['uid']} comm {m['comm']}"
                        for m in members)
    names = {m['comm'] for m in members}
    kind = ''
    if names <= KNOWN_SYSTEM_HELPERS:
        kind = ' [only a known macOS system helper is alive; regia decides]'
    return f'errno {code}; live in group {group}: {listing}{kind}'


def stop_preference_proof_group(process):
    # A worker can outlive the app. Address its group even if the leader exited.
    # macOS killpg answers EPERM when a target has another user's id (killpg(2)),
    # POSIX kill(2) when no target may be signalled; neither says one of ours lives.
    recorded = {process.pid}
    last_error = None
    for sig in (signal.SIGTERM, signal.SIGKILL):
        try:
            recorded |= proof_group_pids(process.pid)
            os.killpg(process.pid, sig)
            deadline = time.monotonic() + 5
            while time.monotonic() < deadline:
                process.poll()  # Reap our own child before checking for group members.
                recorded |= proof_group_pids(process.pid)
                os.killpg(process.pid, 0)
                time.sleep(0.1)
        except ProcessLookupError:
            process.wait(timeout=5)
            return
        except PermissionError as error:
            last_error = error
            if not recorded_pids_alive(recorded):
                process.poll()
                return
            # One of our processes still lives: keep going to the next signal.
    raise RuntimeError('STOP preference proof processes survived shutdown: '
                       + survivors_report(process.pid, last_error))


def preference_sandbox_command(preferences, executable):
    # cfprefsd can write on behalf of the app; CFPreferences can also fall back
    # to writing the plist directly. The two restrictions cover both routes.
    policy = '''(version 1)
        (allow default)
        (deny user-preference-write)
        (deny file-write* (subpath (param "PREFERENCES")))'''
    return ['/usr/bin/sandbox-exec', '-D', 'PREFERENCES=' + str(preferences.resolve()),
            '-p', policy, str(executable)]


@contextmanager
def isolated_preference_launch(app_id, home, bundle, env):
    """Block preference-service writes by the app and its children during this proof."""
    import pwd
    login_home = Path(pwd.getpwuid(os.getuid()).pw_dir).resolve()
    app_name, bundle_name, binary_name = PREFERENCE_PROOFS[app_id]
    executable = bundle / 'Contents/MacOS' / binary_name
    expected = home.resolve() / 'Applications' / bundle_name / 'Contents/MacOS' / binary_name
    if (home.resolve() == login_home or env.get('HOME') != str(home)
            or env.get('CFFIXED_USER_HOME') != str(home)
            or not (home / '.shift280-profile').is_file()
            or executable.resolve() != expected):
        raise RuntimeError(f'STOP {app_name} requires a private profile and installed copy')
    preferences = login_home / 'Library/Preferences'
    check_preferences(app_name, preferences, 'already exists')
    # Launch Services would start a new process outside the proof's sandbox.
    process = subprocess.Popen(
        preference_sandbox_command(preferences, executable), start_new_session=True,
        env=env, cwd=home, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        yield process
    finally:
        opening_error = sys.exc_info()[1]
        failures = []
        try:
            stop_preference_proof_group(process)
        except Exception as error:
            failures.append(f'process cleanup failed: {error}')
        try:
            deadline = time.monotonic() + 10
            while True:
                check_preferences(app_name, preferences, 'appeared outside the profile')
                remaining = deadline - time.monotonic()
                if remaining <= 0:
                    break
                time.sleep(min(0.25, remaining))
        except Exception as error:
            failures.insert(0, str(error))
        if failures:
            if opening_error is not None:
                failures.append(f'opening error: {opening_error}')
            raise RuntimeError(' | '.join(failures))


def native_phase(root, app_id, name, env):
    print('BEGIN NATIVE', app_id, name, flush=True)
    try:
        result = subprocess.run([str(root / 'lotto-cycle'), app_id, name], env=env,
                                capture_output=True, text=True, timeout=920)
    except subprocess.TimeoutExpired as error:
        # TimeoutExpired can carry bytes even when run(text=True) was requested.
        for value in (error.output, error.stderr):
            if value:
                print(value.decode('utf-8', 'replace') if isinstance(value, bytes) else value,
                      end='', flush=True)
        raise RuntimeError('STOP native phase ' + name + ': timeout after 920s') from error
    print(result.stdout, end='', flush=True)
    if result.returncode:
        raise RuntimeError('STOP native phase ' + name + ': ' + result.stderr[-1500:])


def seed_downloads(root, home, app_id, packages):
    """Stage reviewed downloads for the native installer or isolated LabPlot proof."""
    source = root / 'prefetch' / app_id
    if not source.exists() and not source.is_symlink():
        if app_id == 'labplot':
            raise RuntimeError('STOP LabPlot requires the two reviewed DMGs in prefetch/labplot')
        return
    approved = {'grass-gis', 'jasp', 'frescobaldi', 'tigervnc', 'librepcb', 'kid3', 'labplot', 'wireshark'}
    if app_id not in approved or source.resolve() != source or not source.is_dir():
        raise RuntimeError('STOP unapproved or linked predownload directory')
    destination = home / 'Library/Caches/ShiftAnything/downloads'
    if destination.exists() or destination.is_symlink():
        raise RuntimeError('STOP predownload destination already exists')
    def digest_of(path):
        digest = hashlib.sha256()
        with path.open('rb') as stream:
            for chunk in iter(lambda: stream.read(1024 * 1024), b''):
                digest.update(chunk)
        return digest.hexdigest()
    reviewed = []
    for _, name, size, digest, _ in packages:
        package = source / name
        if (Path(name).name != name or name in {'.', '..'} or package.resolve() != package
                or not package.is_file() or package.stat().st_uid != os.getuid()
                or package.stat().st_size != int(size)):
            raise RuntimeError('STOP predownload path or size: ' + name)
        if digest_of(package) != digest:
            raise RuntimeError('STOP predownload SHA-256: ' + name)
        reviewed.append((package, name, digest))
    destination.mkdir()
    for package, name, digest in reviewed:
        target = destination / name
        with package.open('rb') as incoming, target.open('xb') as outgoing:
            shutil.copyfileobj(incoming, outgoing, 1024 * 1024)
        if digest_of(target) != digest:
            raise RuntimeError('STOP copied predownload SHA-256: ' + name)
        print('PASS predownload copied and SHA-256 checked', name, flush=True)


def check_tcc_evidence(log, bid, applications, process_ids, phase_name, reread=None):
    from tcc_permissions import permission_evidence
    pids = {int(pid) for pid in process_ids}

    def inspect(lines):
        evidence = permission_evidence(lines, {bid}, application_root=applications, process_ids=pids)
        services = sorted({service.removeprefix('kTCCService') for row in evidence['requests'] for service in row['services']})
        print('TCC', phase_name, 'services', services, 'prompted', evidence['prompted'], flush=True)
        print('TCC OPEN EVIDENCE', json.dumps(evidence, sort_keys=True), flush=True)
        return evidence

    evidence = inspect(log)
    if not evidence['complete'] and not evidence['prompted'] and reread is not None:
        print('TCC', phase_name, 'retry incomplete evidence', flush=True)
        # A later snapshot can add missing records but cannot erase an observed request.
        evidence = inspect(log + '\n' + reread())
    if not evidence['complete'] or evidence['prompted']:
        raise RuntimeError('STOP permission prompt or incomplete TCC evidence')
    return evidence


def prepare_window_observers(root, common):
    # Run the actual binaries through macOS first-run checks while no app is open.
    # Their self-tests work on synthetic data and do not request access or click.
    deadline = time.monotonic() + common.VERIFICATION_TIMEOUT
    for name in ('window-info', 'verification-window'):
        try:
            result = subprocess.run([str(root / name), '--test'], capture_output=True, text=True,
                                    timeout=common.remaining_wait(deadline, common.VERIFICATION_TIMEOUT))
        except subprocess.TimeoutExpired as error:
            raise RuntimeError(f'STOP preflight of {name} timed out; never answered') from error
        if result.returncode != 0 or not result.stdout.startswith('PASS '):
            raise RuntimeError(f'STOP preflight of {name} failed: ' + (result.stdout + result.stderr)[-1400:])
        print(f'PASS {name} executed its self-test before app opening', flush=True)


def main():
    if not __debug__:
        raise RuntimeError('STOP proof requires enabled assertions')
    app_id, home, out = sys.argv[1:]
    home, out = Path(home), Path(out)
    root = home.parent
    assert root.name == 'proof' and root.parent.name == '.prova'
    assert (root / '.shift-owned').is_file() and (root / '.air-authorized').is_file()
    assert os.environ['HOME'] == str(home) and os.environ['CFFIXED_USER_HOME'] == str(home)
    assert (home / '.shift280-profile').is_file()
    common = load('preliminary', root / 'preliminary-open.py')
    static = load('static_air', root / 'static-air.py')
    opening = load('open_evidence', root / 'open-evidence.py')
    repo = dict(line.split('\t') for line in (root / 'repos.tsv').read_text().splitlines())[app_id]
    packages = [line.split('\t') for line in (root / (app_id + '.tsv')).read_text().splitlines()]
    assert len(packages) == 2
    prepared = json.loads((root / 'prepared-recipes.json').read_text())['recipes']
    recipe = next(item for item in prepared if item['id'] == app_id)
    reviewed = {item['tag']: item for item in recipe['packages']}
    seed_downloads(root, home, app_id, packages)
    allow_qt = app_id in {'frescobaldi', 'scribus', 'kid3', 'mesh-lab', 'jasp',
                         'glaxnimate', 'librepcb', 'labplot', 'grass-gis', 'wireshark'}
    releases = []
    for tag, name, size, digest, url in packages:
        releases.append(dict(tag=tag, version=reviewed[tag]['normalized_version'], name=tag, published_at=None,
                             html_url=recipe.get('release_page') or f'https://github.com/{repo}/releases/tag/{tag}', notes='',
                             prerelease=False, assets=[dict(name=name, size=int(size), sha256=digest, url=url)]))
    (home / 'Library/Caches/ShiftAnything/releases.json').write_text(json.dumps({
        'entries': {}, 'versions': {repo: [int(time.time()), releases[::-1]]}}) + '\n')
    observer = subprocess.run([str(root / 'ax'), str(os.getpid()), 'tree'],
                              capture_output=True, text=True, timeout=20)
    assert 'NO WINDOWS' in observer.stdout and 'trusted=true' in observer.stdout
    print('PASS own AX observer trusted; no permission requested', flush=True)
    if app_id == 'labplot':
        prepare_window_observers(root, common)
        print('LABPLOT PROOF: stage the reviewed private DMGs, observe both openings and move the copy to private Trash', flush=True)
    else:
        print('NATIVE CYCLE: install/open previous, normal update/open current, remove; method A throughout', flush=True)
    env = {key: value for key, value in os.environ.items()
           if key in {'HOME', 'CFFIXED_USER_HOME', 'TMPDIR', 'XDG_CONFIG_HOME', 'XDG_DATA_HOME',
                      'XDG_CACHE_HOME', 'CRAFT_VERSIONS_FILE'}}
    env['PATH'] = '/usr/bin:/bin:/usr/sbin:/sbin'
    def phase(name):
        native_phase(root, app_id, name, env)
    def bundle_gate(tag):
        bundles = list((home / 'Applications').glob('*.app'))
        assert len(bundles) == 1
        bundle = bundles[0]
        checks = {}
        failure = static.inspect_bundle(root, home, bundle, checks, allow_qt=allow_qt)
        (out / ('native-static-' + tag + '.json')).write_text(json.dumps(checks, indent=2) + '\n')
        if failure:
            raise RuntimeError('STOP installed bundle: ' + failure)
        identity = checks['identity']
        assert identity == reviewed[tag]['identity']
        assert checks['signature_identity'] == reviewed[tag]['signature_identity']
        print('PASS copied native bundle static gate', tag, identity, checks['signature_identity'], flush=True)
        return bundle, identity
    def open_check(phase_name, bundle, identity):
        common.system_windows(root)
        opened = datetime.datetime.now().strftime('%Y-%m-%d %H:%M:%S')
        if app_id in PREFERENCE_PROOFS:
            print(f'{recipe["name"]} proof: direct launch with personal preferences protected', flush=True)
            with isolated_preference_launch(app_id, home, bundle, env) as app:
                observe_and_close(phase_name, bundle, identity, opened, app)
        else:
            phase(phase_name)
            observe_and_close(phase_name, bundle, identity, opened)

    def observe_and_close(phase_name, bundle, identity, opened, app=None):
        pattern = '^' + re.escape(str(home / 'Applications')) + '/'
        main_pattern = '^' + re.escape(str(bundle / 'Contents/MacOS')) + '/'
        ids = []
        for _ in range(40):
            common.system_windows(root, verifying_app=recipe['name'])
            if app is not None and app.poll() is not None:
                raise RuntimeError(f"STOP sandboxed {recipe['name']} exited during startup (status {app.returncode})")
            ids = common.pids(['-f', main_pattern])
            if ids:
                break
            time.sleep(0.5)
        if not ids:
            raise RuntimeError('STOP no private app process after native open')
        print('PRIVATE APP PIDS', ids, flush=True)
        for _ in range(16):
            time.sleep(0.5)
            common.system_windows(root, verifying_app=recipe['name'])
        if app_id == 'clipy':
            raise RuntimeError('STOP Clipy excluded for system permission request')
        kind, state = opening.evidence(root, ids[0])
        print('APP OPEN EVIDENCE', kind, '\n' + state, flush=True)
        reject_known_startup_failure(app_id, state)
        bid = identity['CFBundleIdentifier']

        from system_preferences import retry_interrupted

        log_command = ['/usr/bin/log', 'show', '--start', opened, '--style', 'compact',
                       '--predicate', 'subsystem == "com.apple.TCC"']

        def read_tcc_log():
            return retry_interrupted(common.run, log_command, 90)

        def reread_tcc_log():
            time.sleep(1)
            common.system_windows(root, verifying_app=recipe['name'])
            return read_tcc_log()

        check_tcc_evidence(read_tcc_log(), bid, home / 'Applications', ids, phase_name, reread=reread_tcc_log)
        for sig in (signal.SIGTERM, signal.SIGKILL):
            for pid in common.pids(['-f', pattern]):
                try:
                    os.kill(int(pid), sig)
                except ProcessLookupError:
                    pass
            time.sleep(0.5)
        assert not common.pids(['-f', pattern])
        print('PASS private app processes absent after', phase_name, flush=True)
    phase('install')
    bundle, identity = bundle_gate(packages[0][0])
    open_check('open-before', bundle, identity)
    phase('update')
    bundle, identity = bundle_gate(packages[1][0])
    open_check('open', bundle, identity)
    phase('remove')
    assert (home / 'synthetic-user-data.txt').read_bytes() == b'synthetic user data\n'
    result = 'PASS WITH SANDBOXED TEST LAUNCH' if app_id in PREFERENCE_PROOFS else 'PASS NATIVE LIFECYCLE'
    print(result, app_id, 'await outside cleanup and personal Keychain final checks', flush=True)


if __name__ == '__main__':
    try:
        main()
    except Exception as error:
        print('FAIL', error, flush=True)
        sys.exit(1)
