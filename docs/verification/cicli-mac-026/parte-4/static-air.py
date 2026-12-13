#!/usr/bin/env python3
"""Read official package metadata on the assigned Air. Never launch app code."""
import hashlib
import json
import os
from pathlib import Path
import plistlib
import re
import shutil
import subprocess
import sys
import time
import urllib.parse
from xml.parsers.expat import ExpatError

# The Air also runs a copy placed under the checkout's .prova/parte-4.
SCRIPT = Path(__file__).resolve()
REPO = SCRIPT.parents[2] if SCRIPT.parents[1].name == '.prova' else SCRIPT.parents[4]
sys.path.insert(0, str(REPO / 'tools'))
from lettura_statica_mac import load_plist


def command(args, timeout=120):
    result = subprocess.run(args, capture_output=True, timeout=timeout)
    return result.returncode, (result.stdout + result.stderr).decode('utf-8', 'replace')


def inspect_bundle(root, work, bundle, checks, *, allow_qt=False):
    info_path = bundle / 'Contents/Info.plist'
    if not info_path.resolve().is_relative_to(bundle.resolve()):
        return 'Info.plist esterno al bundle: non letto'
    try:
        info = load_plist(info_path.read_bytes())
    except (ExpatError, OSError, ValueError):
        return 'Info.plist illeggibile'
    if not isinstance(info, dict):
        return 'Info.plist illeggibile'
    checks['identity'] = {k: info.get(k) for k in ('CFBundleIdentifier', 'CFBundleShortVersionString', 'CFBundleVersion', 'CFBundleExecutable')}
    executable = bundle / 'Contents/MacOS' / info['CFBundleExecutable']
    if not executable.resolve().is_relative_to(bundle.resolve()):
        return 'eseguibile esterno al bundle: nessuna apertura'
    code, archs = command(['/usr/bin/lipo', '-archs', str(executable)])
    checks['archs'] = archs.strip()
    if code:
        return 'architettura arm64 del main non verificabile: lipo rifiuta il file'
    if 'arm64' not in archs.split():
        return 'nessuna architettura arm64 nel main del bundle'
    code, identity = command(['/usr/bin/codesign', '-dv', str(bundle)])
    checks['signature_identity'] = [x for x in identity.splitlines() if x.startswith(('Identifier=', 'TeamIdentifier='))]
    code, signature = command(['/usr/bin/codesign', '--verify', '--all-architectures', '--deep', '--strict', str(bundle)])
    checks['codesign'] = 'PASS' if not code else signature.replace(str(work), '<package>')[-600:]
    if code or not any(x.startswith('TeamIdentifier=') and x != 'TeamIdentifier=not set' for x in checks['signature_identity']):
        return 'firma Developer ID valida assente'
    code, verdict = command(['/usr/sbin/spctl', '-a', '-vv', '-t', 'execute', str(bundle)])
    checks['gatekeeper'] = [x.strip() for x in verdict.splitlines() if x.startswith(('source=', 'origin='))]
    if code or 'source=Notarized Developer ID' not in verdict:
        return 'notarizzazione Developer ID non accettata'
    code, permissions = command(['/bin/bash', '-c', 'source "$1"; permission_keys "$2"',
                                 'static-permissions', str(root / 'permission-keys.sh'), str(bundle)])
    checks['permissions'] = permissions.replace(str(work), '<package>').strip()
    if code:
        return 'permessi TCC/AppleEvents/App Sandbox rilevati'
    # A helper can carry its own sandbox entitlement, independent of the app.
    for parent, dirs, files in os.walk(bundle, followlinks=False):
        for name in dirs:
            path = Path(parent) / name
            if path.is_symlink() or not name.endswith(('.app', '.xpc', '.appex')):
                continue
            code, entitlements = command(['/usr/bin/codesign', '-d', '--entitlements', ':-', str(path)])
            if code:
                return 'entitlements helper non leggibili: nessuna apertura'
            if '<key>com.apple.security.app-sandbox</key>' in entitlements:
                return 'App Sandbox nel helper: container personale non escluso'
    if info.get('SMPrivilegedExecutables'):
        return 'helper privilegiato dichiarato; non eseguito'
    frameworks = []
    binaries = [executable]  # lipo already proved this is a Mach-O, including FAT64.
    for parent, dirs, files in os.walk(bundle, followlinks=False):
        for name in dirs:
            if re.match(r'(Qt\w*\.framework|PyQt\w*|PySide\w*)$', name):
                frameworks.append(name)
        for name in files:
            path = Path(parent) / name
            if path.is_symlink() or path == executable:
                continue
            if path.suffix in ('.dylib', '.so') or '.framework/' in str(path) or '/Contents/MacOS/' in str(path):
                with path.open('rb') as stream:
                    if stream.read(4) in (b'\xcf\xfa\xed\xfe', b'\xfe\xed\xfa\xcf', b'\xca\xfe\xba\xbe', b'\xbe\xba\xfe\xca', b'\xca\xfe\xba\xbf', b'\xbf\xba\xfe\xca'):
                        binaries.append(path)
    checks['qt_frameworks'] = sorted(set(frameworks))
    if frameworks and not allow_qt:
        return 'Qt rilevato: destinazione CFPreferences privata non dimostrata, esclusione prudente'
    symbols = set()
    unreadable = []
    for binary in binaries:
        code, names = command(['/usr/bin/nm', '-u', str(binary)], 30)
        if code:
            unreadable.append(str(binary.relative_to(bundle)))
            continue
        symbols.update(re.findall(r'_CFPreferences\w+|_OBJC_CLASS_\$_NSUserDefaults|_\$s\w*UserDefaults[\w$]*', names))
    checks['preferences_imports'] = sorted(symbols)
    checks['preferences_imports_unreadable'] = unreadable
    # Importing a preference API does not prove a write outside CFFIXED_USER_HOME.
    # The runtime guard must stop the proof if a personal domain actually changes.
    return ''


def inspect(root, item, *, allow_qt=False):
    app_id, url = item['id'], item['url']
    assert re.fullmatch(r'[a-z0-9-]+', app_id)
    assert url.startswith('https://')
    work = root / 'packages' / app_id
    assert not work.exists()
    # Exact paths are recorded before creation and before any cleanup.
    with (root / 'cleanup-paths.txt').open('a') as plan:
        plan.write(str(work) + '\n')
    work.mkdir(parents=True)
    (work / '.owned-static').touch()
    parsed_path = Path(urllib.parse.unquote(urllib.parse.urlparse(url).path))
    filename = item.get('filename') or (parsed_path.parent.name if parsed_path.name == 'download' else parsed_path.name)
    assert filename not in ('', '.', '..') and '/' not in filename and '\\' not in filename
    archive = work / filename
    mounts = []
    result = dict(item, at=time.strftime('%Y-%m-%dT%H:%M:%S%z'), checks={})
    checks = result['checks']
    try:
        download_timeout = item.get('download_timeout', 300)
        assert isinstance(download_timeout, int) and 1 <= download_timeout <= 900
        code, diagnostic = command(['/usr/bin/curl', '--proto', '=https', '--proto-redir', '=https',
                                    '-fLsS', '--max-time', str(download_timeout), '--max-filesize', '2200000000',
                                    '-o', str(archive), url], download_timeout + 10)
        if code:
            result['stop'] = 'download: ' + diagnostic[-400:]
            return result
        result['bytes'] = archive.stat().st_size
        digest = hashlib.sha256()
        with archive.open('rb') as stream:
            for block in iter(lambda: stream.read(1024 * 1024), b''):
                digest.update(block)
        result['sha256'] = digest.hexdigest()
        current = archive
        for level in range(3):
            directory = work / ('content-' + str(level))
            directory.mkdir()
            if current.name.endswith('.dmg'):
                code, info = command(['/usr/bin/hdiutil', 'imageinfo', '-plist', str(current)])
                if code or plistlib.loads(info.encode()).get('Properties', {}).get('Software License Agreement'):
                    result['stop'] = 'DMG non leggibile o con SLA: non montato, nessuna risposta'
                    return result
                code, diagnostic = command(['/usr/bin/hdiutil', 'attach', '-readonly', '-nobrowse', '-noautoopen',
                                            '-verify', '-mountpoint', str(directory), str(current)])
                if code:
                    result['stop'] = 'mount rifiutato: ' + diagnostic[-400:]
                    return result
                mounts.append(directory)
            elif current.name.endswith(('.zip', '.tar', '.tar.gz', '.tar.bz2', '.tgz', '.tbz2')):
                code, listing = command(['/usr/bin/tar', '-tf', str(current)])
                if code or any(Path(x).is_absolute() or '..' in Path(x).parts for x in listing.splitlines()):
                    result['stop'] = 'archivio non ispezionabile in sicurezza'
                    return result
                extract = (['/usr/bin/ditto', '-x', '-k', str(current), str(directory)]
                           if current.name.endswith('.zip') else
                           ['/usr/bin/tar', '-xf', str(current), '-C', str(directory)])
                checks.setdefault('extractors', []).append(Path(extract[0]).name)
                code, diagnostic = command(extract, 180)
                if code:
                    result['stop'] = 'estrazione rifiutata: ' + diagnostic[-400:]
                    return result
            else:
                result['stop'] = 'formato senza app portabile: nessuna esecuzione'
                return result
            bundles = []
            nested = []
            for parent, dirs, files in os.walk(directory, followlinks=False):
                for name in list(dirs):
                    path = Path(parent) / name
                    if path.is_symlink():
                        dirs.remove(name)
                    elif name.endswith('.app'):
                        bundles.append(path)
                        dirs.remove(name)
                for name in files:
                    path = Path(parent) / name
                    if not path.is_symlink() and name.endswith(('.dmg', '.zip', '.tar', '.tar.gz', '.tar.bz2', '.tbz2')):
                        nested.append(path)
            if bundles or len(nested) != 1:
                break
            checks.setdefault('nested_archives', []).append(str(nested[0].relative_to(directory)))
            current = nested[0]
        checks['bundles'] = [str(x.relative_to(directory)) for x in bundles]
        if not bundles:
            checks['archive_entries'] = sorted(str(x.relative_to(directory)) for x in directory.rglob('*')
                                                if len(x.relative_to(directory).parts) <= 3)[:100]
            result['stop'] = 'nessun bundle app unico; eventuali pkg/helper non eseguiti'
            return result
        for bundle in bundles:
            record = {'bundle': str(bundle.relative_to(directory))}
            checks.setdefault('bundle_checks', []).append(record)
            failure = inspect_bundle(root, work, bundle, record, allow_qt=allow_qt)
            if failure:
                result['stop'] = failure
                return result
        result['stop'] = ''
        result['static_pass'] = True
        return result
    except Exception as error:
        result['stop'] = type(error).__name__ + ': ' + str(error).replace(str(work), '<package>')[-500:]
        return result
    finally:
        for mount in reversed(mounts):
            code, diagnostic = command(['/usr/bin/hdiutil', 'detach', str(mount)])
            if code:
                raise RuntimeError('STOP: owned image is still mounted; no cleanup or next app')
        planned = (root / 'cleanup-paths.txt').read_text().splitlines()
        assert str(work) in planned and work.parent == root / 'packages' and (work / '.owned-static').is_file()
        shutil.rmtree(work)


def main():
    root = Path.cwd().resolve()
    assert os.uname().machine == 'arm64' and (root / '.shift-owned').is_file() and (root / '.air-authorized').is_file()
    assert root.name == 'parte-4' and root.parent.name == '.prova'
    (root / 'out-v2').mkdir(exist_ok=True)
    for item in json.loads(Path(sys.argv[1]).read_text()):
        output = root / 'out-v2' / (item['id'] + '.json')
        if output.exists():
            continue
        if shutil.disk_usage(root).free < 9 * 1024**3:
            raise RuntimeError('STOP: free space below 9 GiB')
        result = inspect(root, item)
        output.write_text(json.dumps(result, indent=2) + '\n')
        print(item['id'], 'STATIC PASS' if result.get('static_pass') else result['stop'], flush=True)


if __name__ == '__main__':
    main()
