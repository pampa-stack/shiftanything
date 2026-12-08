"""Closed metadata-only noise policy authorized by MAIN on 8 December 2026."""
SYSTEM_DOMAINS = frozenset({
    'ContextStoreAgent', 'TokenBucketRateLimiter', 'diagnostics_agent',
    'familycircled', 'knowledge-agent', 'pbs', 'siriknowledged',
    'mbuseragent', 'sharedfilelistd', 'loginwindow',
})


def system_preference_name(name):
    if not name.endswith('.plist'):
        return False
    domain = name.removesuffix('.plist')
    return (domain in SYSTEM_DOMAINS or domain.startswith('com.apple.')
            or domain.startswith('systemgroup.com.apple.'))


def system_shared_file_list(path, login_home):
    """Exact macOS recent-items directory; never a similarly named or linked entry."""
    recent = login_home / 'Library/Application Support/com.apple.sharedfilelist'
    if recent.is_symlink() or not recent.is_dir() or path.is_symlink():
        return False
    if path == recent:
        return True
    return (path.is_relative_to(recent) and path.is_file()
            and path.resolve().is_relative_to(recent.resolve()))


def system_help_cache(path, login_home):
    """Only the exact Apple Help cache; never values, links or sibling paths."""
    cache = login_home / 'Library/Caches/com.apple.helpd'
    if cache.is_symlink() or not cache.is_dir() or path.is_symlink():
        return False
    if path == cache:
        return True
    return (path.is_relative_to(cache) and path.is_file()
            and path.resolve().is_relative_to(cache.resolve()))


def loaded_launchd_labels():
    """Labels only, no job arguments, environment or personal preference contents."""
    import re
    import subprocess
    result = subprocess.run(['/bin/launchctl', 'list'], capture_output=True, text=True, timeout=5)
    if result.returncode:
        raise RuntimeError('STOP cannot list loaded launchd labels')
    labels = set()
    lines = result.stdout.splitlines()
    if not lines or lines[0].split() != ['PID', 'Status', 'Label']:
        raise RuntimeError('STOP unexpected loaded launchd list format')
    for line in lines[1:]:
        parts = line.split(maxsplit=2)
        if len(parts) != 3 or not re.fullmatch(r'-|[0-9]+', parts[0]) or not re.fullmatch(r'-?[0-9]+', parts[1]):
            raise RuntimeError('STOP unexpected loaded launchd entry format')
        if re.fullmatch(r'[A-Za-z0-9][A-Za-z0-9_.-]{0,254}', parts[2]):
            labels.add(parts[2])
    return frozenset(labels)


def loaded_preference_label(path, prefs, labels, app_domains, applications=None):
    """Only a regular existing preference whose exact domain is a loaded other job."""
    import re
    if path.is_symlink() or not path.is_file() or not path.name.endswith('.plist'):
        return None
    if path.parent == prefs:
        domain = path.name.removesuffix('.plist')
    elif path.parent == prefs / 'ByHost':
        match = re.fullmatch(r'(.+)\.([a-fA-F0-9]{8}(?:-[a-fA-F0-9]{4}){3}-[a-fA-F0-9]{12})\.plist', path.name)
        if not match:
            return None
        domain = match.group(1)
    else:
        return None
    if any(domain == owned or domain.startswith(owned + '.') for owned in app_domains):
        return None
    if domain in labels:
        return domain
    records = (applications or {}).get(domain, ())
    return records[0] if records else None


def launchd_notice(path, label):
    import datetime
    utc = datetime.timezone.utc
    mtime = datetime.datetime.fromtimestamp(path.stat().st_mtime, utc).isoformat()
    observed = datetime.datetime.now(utc).isoformat()
    if isinstance(label, tuple):
        pid, executable, start, job = label
        label = f'{job}; pid={pid}; executable={executable}; process_start={start}'
    print(f'NOTICE loaded other launchd agent; label={label}; mtime_utc={mtime}; '
          f'observed_utc={observed}; never touched: {path}', flush=True)


def running_launchd_apps(labels):
    """Only loaded application jobs: PID, executable, start time, public bundle ID."""
    import plistlib
    import re
    import subprocess
    from pathlib import Path
    if not any(label.startswith('application.') for label in labels):
        return {}
    result = subprocess.run(['/bin/launchctl', 'list'], capture_output=True, text=True, timeout=5)
    if result.returncode or not result.stdout.splitlines() or result.stdout.splitlines()[0].split() != ['PID', 'Status', 'Label']:
        raise RuntimeError('STOP cannot inspect loaded application jobs')
    apps = {}
    for line in result.stdout.splitlines()[1:]:
        parts = line.split(maxsplit=2)
        if len(parts) != 3 or not parts[0].isdigit() or parts[2] not in labels or not parts[2].startswith('application.'):
            continue
        pid, _, label = parts
        process = subprocess.run(['/bin/ps', '-p', pid, '-o', 'comm='], capture_output=True, text=True, timeout=5)
        executable = process.stdout.strip()
        marker = '.app/Contents/MacOS/'
        if process.returncode or not executable.startswith('/') or marker not in executable:
            continue
        app = Path(executable.split(marker, 1)[0] + '.app')
        if app.is_symlink() or not app.is_dir() or not Path(executable).is_file():
            continue
        try:
            with (app / 'Contents/Info.plist').open('rb') as stream:
                domain = plistlib.load(stream).get('CFBundleIdentifier')
        except (OSError, ValueError, plistlib.InvalidFileException):
            continue
        if not isinstance(domain, str) or not re.fullmatch(r'[A-Za-z0-9][A-Za-z0-9_.-]{0,254}', domain) or not label.startswith('application.' + domain + '.'):
            continue
        running = subprocess.run(['/usr/bin/pgrep', '-f', '^' + re.escape(executable) + r'($| )'], capture_output=True, text=True, timeout=5)
        start = subprocess.run(['/bin/ps', '-p', pid, '-o', 'lstart='], capture_output=True, text=True, timeout=5)
        if running.returncode or pid not in running.stdout.splitlines() or start.returncode or not start.stdout.strip():
            continue
        apps.setdefault(domain, []).append((pid, executable, start.stdout.strip(), label))
    return {domain: tuple(records) for domain, records in apps.items()}


def application_still_running(record, apps):
    return any(record in records for records in apps.values())
