#!/usr/bin/env python3
"""Own Air proof: old install/open, normal update, new open, native remove."""
import datetime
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
    """Optional MAIN-authorized predownload, still rechecked by the native backend."""
    source = root / 'prefetch' / app_id
    if not source.exists() and not source.is_symlink():
        return
    approved = {'grass-gis', 'jasp', 'frescobaldi', 'tigervnc', 'librepcb', 'kid3', 'labplot'}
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


def main():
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
                         'glaxnimate', 'librepcb', 'labplot', 'grass-gis'}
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
        phase(phase_name)
        pattern = '^' + re.escape(str(home / 'Applications')) + '/'
        main_pattern = '^' + re.escape(str(bundle / 'Contents/MacOS')) + '/'
        ids = []
        for _ in range(40):
            common.system_windows(root, verifying_app=recipe['name'])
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
        log = common.run(['/usr/bin/log', 'show', '--start', opened, '--style', 'compact',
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
        print('TCC', phase_name, 'services', sorted({s for s, _ in asked.values()}), 'prompted', prompted, flush=True)
        if prompted or not any(f'identifier={bid},' in line for line in lines):
            raise RuntimeError('STOP permission prompt or missing TCC attribution evidence')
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
    print('PASS NATIVE LIFECYCLE', app_id, 'await outside cleanup and personal Keychain final checks', flush=True)


if __name__ == '__main__':
    try:
        main()
    except Exception as error:
        print('FAIL', error, flush=True)
        sys.exit(1)
