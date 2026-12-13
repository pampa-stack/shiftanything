#!/usr/bin/env python3
"""One preliminary open, never a native lifecycle qualification. Own proof tool."""
import datetime
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import plistlib
import re
import signal
import subprocess
import sys
import time


def run(args, timeout=120):
    result = subprocess.run(args, capture_output=True, text=True, timeout=timeout)
    if result.returncode:
        raise RuntimeError(f'STOP command {Path(args[0]).name} exit={result.returncode}: '
                           + (result.stdout + result.stderr)[-1400:])
    return result.stdout


def pids(args, timeout=10):
    try:
        result = subprocess.run(['/usr/bin/pgrep', *args], capture_output=True, text=True, timeout=timeout)
    except subprocess.TimeoutExpired as error:
        raise RuntimeError('STOP process enumeration timed out; never answered') from error
    if result.returncode not in (0, 1):
        raise RuntimeError('STOP process enumeration failed')
    return result.stdout.split()


def verification_only(observation, app_name):
    if (not app_name or observation.get('owner') != 'CoreServicesUIAgent'
            or observation.get('incomplete') is not False):
        return False
    windows = observation.get('windows')
    if not isinstance(windows, list) or len(windows) != 1 or not windows[0]:
        return False
    labels = {prefix + name + suffix for prefix in ('Verifico ', 'Verifying ')
              for name in (app_name, '“' + app_name + '”', '"' + app_name + '"')
              for suffix in ('…', '...')}
    progress = cancel = title = 0
    for node in windows[0]:
        role, text = node.get('role'), node.get('text')
        if not isinstance(text, str):
            return False
        if role in {'AXWindow', 'AXStaticText'}:
            if text:
                if text not in labels:
                    return False
                title += 1
        elif role == 'AXProgressIndicator':
            progress += 1
        elif role == 'AXButton':
            if text in {'Annulla', 'Cancel', 'interrompi progresso'}:
                cancel += 1
            elif text or node.get('subrole') not in {'AXCloseButton', 'AXMinimizeButton', 'AXZoomButton'}:
                return False
        elif role not in {'AXGroup', 'AXImage'}:
            return False
    return title > 0 and progress == 1 and cancel == 1


VERIFICATION_TIMEOUT = 300


def remaining_wait(deadline, limit):
    if deadline is None:
        return limit
    remaining = deadline - time.monotonic()
    if remaining <= 0:
        raise RuntimeError(f'STOP macOS verification timeout after {VERIFICATION_TIMEOUT}s; never answered')
    return min(limit, remaining)


def system_windows(root, verifying_app=None):
    deadline = None
    while True:
        verification_seen = False
        for agent in ('UserNotificationCenter', 'SecurityAgent', 'universalAccessAuthWarn', 'CoreServicesUIAgent'):
            for pid in pids(['-x', agent], timeout=remaining_wait(deadline, 10)):
                if system_window(root, agent, pid, verifying_app, deadline):
                    if verification_seen:
                        raise RuntimeError('STOP multiple verification windows; never answered')
                    if deadline is None:
                        deadline = time.monotonic() + VERIFICATION_TIMEOUT
                        print('NOTICE macOS verification only; never touched: ' + verifying_app, flush=True)
                    verification_seen = True
        if not verification_seen:
            if deadline is not None:
                elapsed = VERIFICATION_TIMEOUT - remaining_wait(deadline, VERIFICATION_TIMEOUT)
                print(f'PASS macOS verification disappeared after {elapsed:.3f}s: {verifying_app}', flush=True)
            return
        time.sleep(remaining_wait(deadline, 0.5))


def system_window(root, agent, pid, verifying_app, deadline=None):
    read_deadline = time.monotonic() + 3 if agent == 'CoreServicesUIAgent' and verifying_app else None
    def observe(args):
        timeout = remaining_wait(deadline, 20)
        if read_deadline is not None:
            timeout = min(timeout, read_deadline - time.monotonic())
            if timeout <= 0:
                raise RuntimeError('STOP system window unreadable after 3s; never answered')
        try:
            return subprocess.run(args, capture_output=True, text=True, timeout=timeout)
        except subprocess.TimeoutExpired as error:
            raise RuntimeError('STOP system window read timed out; never answered') from error
    pending = None
    while True:
        windows = observe([str(root / 'window-info'), pid])
        window_state = windows.stdout + windows.stderr
        visible_count = sum(line.startswith('CGWINDOW pid=' + pid + ' ') for line in window_state.splitlines())
        if visible_count > 1:
            raise RuntimeError('STOP system window: multiple visible windows for ' + agent)
        visible = windows.returncode == 0 and visible_count == 1
        if not visible and not (windows.returncode == 1 and window_state.strip() == 'NO ONSCREEN WINDOW FOR PRIVATE PID ' + pid):
            raise RuntimeError('STOP cannot read system CG windows: ' + agent)
        tree = observe([str(root / 'ax'), pid, 'tree'])
        state = tree.stdout + tree.stderr
        if tree.returncode and not (tree.returncode == 1 and 'NO WINDOWS' in state and 'trusted=true' in state):
            raise RuntimeError('STOP cannot read system windows: ' + agent)
        if not visible and 'AXWindow' not in state:
            if pending is not None:
                raise RuntimeError('STOP system window disappeared before identification; never answered')
            if (deadline is not None and agent == 'CoreServicesUIAgent'
                    and (tree.returncode != 1 or state.strip() != 'NO WINDOWS AXStatus=0 trusted=true')):
                raise RuntimeError('STOP AX could not confirm the end of macOS verification; never answered')
            return False
        retry = False
        if agent == 'CoreServicesUIAgent' and verifying_app:
            detail = observe([str(root / 'verification-window'), pid])
            try:
                observation = json.loads(detail.stdout) if detail.returncode == 0 else {}
                exact = isinstance(observation, dict) and verification_only(observation, verifying_app)
                allowed = visible and exact
                # Retry only missing/incomplete evidence, never a complete foreign dialog.
                # The window may appear after the first CG sample, before the detailed observer runs.
                retry = ((exact and not visible) or detail.returncode == 1
                         or (detail.returncode == 0 and isinstance(observation, dict)
                             and observation.get('owner') == agent
                             and (observation.get('incomplete') is True or not observation.get('windows'))))
            except (ValueError, TypeError, AttributeError):
                allowed = False
            print('VERIFICATION OBSERVER\n' + detail.stdout + detail.stderr, flush=True)
            if allowed:
                return True
        print('SYSTEM WINDOW ' + agent + '\n' + window_state + '\nAX\n' + state, flush=True)
        if retry:
            if pending is None:
                pending = time.monotonic()
                print('STOP pending identification; read-only retries for at most 3s; no app action', flush=True)
            if time.monotonic() - pending < 3:
                time.sleep(remaining_wait(deadline, 0.25))
                continue
        raise RuntimeError('STOP system window; never answered')

def main():
    app_id, home, out = sys.argv[1:]
    home, out = Path(home), Path(out)
    root = home.parent
    assert root.name == 'proof' and root.parent.name == '.prova'
    assert (root / '.shift-owned').is_file() and (root / '.air-authorized').is_file()
    assert os.environ['HOME'] == str(home) and (home / '.shift280-profile').is_file()
    observer = subprocess.run([str(root / 'ax'), str(os.getpid()), 'tree'], capture_output=True, text=True, timeout=20)
    if 'NO WINDOWS' not in observer.stdout or 'trusted=true' not in observer.stdout:
        raise RuntimeError('STOP AX observer unavailable; no permission requested')
    print('PASS AX observer trusted; only own process checked', flush=True)
    job = next(x for x in json.loads((root / 'preliminary-jobs.json').read_text()) if x['id'] == app_id)
    assert re.fullmatch('[a-z0-9-]+', app_id) and job['url'].startswith('https://')
    print('PRELIMINARY ONLY: no native install/update qualification', app_id, flush=True)
    archive = home / 'tmp/current.dmg'
    run(['/usr/bin/curl', '--proto', '=https', '--proto-redir', '=https', '-fLsS',
         '--max-time', '900', '--max-filesize', '2200000000', '-o', str(archive), job['url']], 910)
    digest = hashlib.sha256()
    with archive.open('rb') as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b''):
            digest.update(block)
    assert archive.stat().st_size == job['bytes'] and digest.hexdigest() == job['sha256']
    print('PASS ARTIFACT', archive.stat().st_size, digest.hexdigest(), job['url'], flush=True)
    info = plistlib.loads(subprocess.check_output(['/usr/bin/hdiutil', 'imageinfo', '-plist', str(archive)], stderr=subprocess.PIPE))
    if info.get('Properties', {}).get('Software License Agreement'):
        raise RuntimeError('STOP DMG has SLA; never mounted or answered')
    mount = home / 'tmp/mount'
    mount.mkdir()
    run(['/usr/bin/hdiutil', 'attach', '-readonly', '-nobrowse', '-noautoopen', '-verify',
         '-mountpoint', str(mount), str(archive)])
    installed = home / 'Applications' / Path(job['bundle']).name
    try:
        bundle = mount / job['bundle']
        assert bundle.resolve().is_relative_to(mount.resolve()) and not bundle.is_symlink()
        run(['/usr/bin/ditto', '--norsrc', '--noextattr', '--noacl', str(bundle), str(installed)])
    finally:
        run(['/usr/bin/hdiutil', 'detach', str(mount)])
    spec = importlib.util.spec_from_file_location('static_air', root / 'static-air.py')
    static = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(static)
    checks = {}
    failure = static.inspect_bundle(root, home, installed, checks)
    (out / 'preliminary-static.json').write_text(json.dumps(checks, indent=2) + '\n')
    if failure:
        raise RuntimeError('STOP installed copy: ' + failure)
    assert checks['identity'] == job['identity'] and checks['signature_identity'] == job['signature_identity']
    print('PASS copied bundle arm64, Developer ID notarized, permissions; identity', checks['identity'], flush=True)
    system_windows(root)
    opened = datetime.datetime.now().strftime('%Y-%m-%d %H:%M:%S')
    executable = installed / 'Contents/MacOS' / checks['identity']['CFBundleExecutable']
    assert executable.resolve().is_relative_to(installed.resolve())
    assert os.environ['CFFIXED_USER_HOME'] == str(home)
    # Direct exec inherits the proof's private HOME before the app starts.
    # Discard app output: a clipboard manager may print personal clipboard data.
    app_process = subprocess.Popen([str(executable)], cwd=home, env=dict(os.environ),
                                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    print('LAUNCH direct executable; inherited private HOME and CFFIXED_USER_HOME', flush=True)
    pattern = '^' + re.escape(str(home / 'Applications')) + '/'
    main_pattern = '^' + re.escape(str(installed / 'Contents/MacOS')) + '/'
    process_ids = []
    for _ in range(40):
        system_windows(root)
        process_ids = pids(['-f', main_pattern])
        if process_ids:
            break
        time.sleep(0.5)
    if not process_ids:
        raise RuntimeError('STOP no app process after open')
    print('PRIVATE APP PIDS', process_ids, flush=True)
    for _ in range(16):
        time.sleep(0.5)
        system_windows(root)
    # Read only; no click, key press, permission answer or app configuration.
    # A clipboard manager might expose the person's current clipboard in AX.
    # Its preliminary probe reads only window roles, never any content.
    state = run(([str(root / 'ax-roles'), process_ids[0]] if app_id == 'clipy'
                 else [str(root / 'ax'), process_ids[0], 'tree']), 20)
    print('APP A11Y\n' + state, flush=True)
    if 'AXWindow' not in state and 'AXMenuBar' not in state:
        raise RuntimeError('STOP no accessible window or menu bar')
    bid = checks['identity']['CFBundleIdentifier']
    log = run(['/usr/bin/log', 'show', '--start', opened, '--style', 'compact',
               '--predicate', 'subsystem == "com.apple.TCC"'], 90)
    lines = log.splitlines()
    ours = {m.group(1) for line in lines if 'AUTHREQ_ATTRIBUTION' in line and f'identifier={bid},' in line
            for m in [re.search(r'msgID=([0-9.]+)', line)] if m}
    asked = {}
    for line in lines:
        message = re.search(r'msgID=([0-9.]+)', line)
        if not message or message.group(1) not in ours:
            continue
        service = re.search(r'service=(kTCCService\w+)', line)
        if service:
            asked.setdefault(message.group(1), [service.group(1)[11:], False])
        if 'PROMPT' in line.upper() and message.group(1) in asked:
            asked[message.group(1)][1] = True
    prompted = sorted({service for service, shown in asked.values() if shown})
    print('TCC services', sorted({s for s, _ in asked.values()}), 'prompted', prompted, flush=True)
    if prompted or not any(f'identifier={bid},' in line for line in lines):
        raise RuntimeError('STOP permission prompt or missing TCC attribution evidence')
    for sig in (signal.SIGTERM, signal.SIGKILL):
        for pid in pids(['-f', pattern]):
            try:
                os.kill(int(pid), sig)
            except ProcessLookupError:
                pass
        time.sleep(0.5)
    assert not pids(['-f', pattern])
    app_process.wait(timeout=5)
    installed.rename(home / '.Trash' / installed.name)
    print('PASS preliminary app closed, private Trash; native lifecycle NOT RUN', flush=True)


if __name__ == '__main__':
    try:
        main()
    except Exception as error:
        print('FAIL', error, flush=True)
        sys.exit(1)
