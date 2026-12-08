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


def loaded_preference_label(path, prefs, labels, app_domains):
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
    return domain if domain in labels else None


def launchd_notice(path, label):
    import datetime
    utc = datetime.timezone.utc
    mtime = datetime.datetime.fromtimestamp(path.stat().st_mtime, utc).isoformat()
    observed = datetime.datetime.now(utc).isoformat()
    print(f'NOTICE loaded other launchd agent; label={label}; mtime_utc={mtime}; '
          f'observed_utc={observed}; never touched: {path}', flush=True)
