"""Closed metadata-only noise policy authorized by MAIN on 8 December 2026."""
import errno


def retry_interrupted(read, *args):
    """Restart an interrupted read at most twice, propagating every other error."""
    for _ in range(2):
        try:
            return read(*args)
        except OSError as error:
            if error.errno != errno.EINTR:
                raise
    return read(*args)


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
    return (path.is_relative_to(recent) and (path.is_file() or path.is_dir())
            and path.resolve().is_relative_to(recent.resolve()))


def system_help_cache(path, login_home):
    """Only the exact Apple Help cache; never values, links or sibling paths."""
    cache = login_home / 'Library/Caches/com.apple.helpd'
    if cache.is_symlink() or not cache.is_dir() or path.is_symlink():
        return False
    if path == cache:
        return True
    return (path.is_relative_to(cache) and (path.is_file() or path.is_dir())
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
        pid, executable, start, job = label[:4]
        label = f'{job}; pid={pid}; executable={executable}; process_start={start}'
    print(f'NOTICE loaded other launchd agent; label={label}; mtime_utc={mtime}; '
          f'observed_utc={observed}; never touched: {path}', flush=True)


def running_app_storage_record(path, login_home, app_domains, applications, tested_home=None):
    """Existing other-app storage metadata only; caller checks continuous process."""
    if path.is_symlink() or not (path.is_file() or path.is_dir()):
        return None
    http = login_home / 'Library/HTTPStorages'
    cache = login_home / 'Library/Caches'
    from pathlib import Path
    for domain, records in applications.items():
        for record in records:
            if tested_home is not None and Path(record[1]).is_relative_to(tested_home):
                continue
            if any(name == owned or name.startswith(owned + '.') or owned.startswith(name + '.')
                   for name in {domain, record[3]} for owned in app_domains):
                continue
            aliases = record[4] if len(record) > 4 else ()
            for name in {domain, record[3], *aliases}:
                if any(name == owned or name.startswith(owned + '.') or owned.startswith(name + '.')
                       for owned in app_domains):
                    continue
                matches = ((name in {domain, record[3]} and path.parent == http and path.is_file()
                            and (path.name == name or path.name.startswith(name + '.')))
                           or (name in {domain, record[3]} and path.parent == cache and path.name == name))
                folders = ('Application Support', 'Caches', 'HTTPStorages', 'Containers') if '.app/Contents/MacOS/' in record[1] else ('Caches',)
                for folder in folders:
                    # Loaded labels remain the old daemon/cache rule. The new
                    # directory rule uses only bundle ID or names from Info.plist.
                    if folder != 'Caches' and name not in {domain, *aliases}:
                        continue
                    anchor = login_home / 'Library' / folder / name
                    if (anchor.is_dir() and not anchor.is_symlink()
                            and path.is_relative_to(anchor) and path.resolve().is_relative_to(anchor.resolve())):
                        matches = True
                        break
                if matches:
                    return record
    return None


def kernel_process_path(pid):
    """Read the executable path, never argv; launchd jobs can replace their name."""
    import ctypes
    try:
        lib = ctypes.CDLL('/usr/lib/libproc.dylib', use_errno=True)
        query = lib.proc_pidpath
        query.argtypes = [ctypes.c_int, ctypes.c_void_p, ctypes.c_uint32]
        query.restype = ctypes.c_int
        buffer = ctypes.create_string_buffer(4096)
        return buffer.value.decode() if query(int(pid), buffer, len(buffer)) > 0 else ''
    except (OSError, ValueError, UnicodeError, AttributeError):
        return ''


def running_launchd_apps(labels):
    """Running launchd jobs: label, optional app bundle ID, PID/path/start metadata."""
    import plistlib
    import re
    import subprocess
    from pathlib import Path
    if not labels:
        return {}
    result = subprocess.run(['/bin/launchctl', 'list'], capture_output=True, text=True, timeout=5)
    if result.returncode or not result.stdout.splitlines() or result.stdout.splitlines()[0].split() != ['PID', 'Status', 'Label']:
        raise RuntimeError('STOP cannot inspect loaded application jobs')
    apps = {}
    for line in result.stdout.splitlines()[1:]:
        parts = line.split(maxsplit=2)
        if len(parts) != 3 or not parts[0].isdigit() or parts[2] not in labels:
            continue
        pid, _, label = parts
        process = subprocess.run(['/bin/ps', '-p', pid, '-o', 'comm='], capture_output=True, text=True, timeout=5)
        executable = process.stdout.strip()
        if not executable.startswith('/'):
            executable = kernel_process_path(pid)
        marker = '.app/Contents/MacOS/'
        if (process.returncode or not executable.startswith('/')
                or Path(executable).is_symlink() or not Path(executable).is_file()):
            continue
        if marker not in executable:
            # Daemons have no app bundle. Require the kernel path and exact
            # loaded label; never inspect job arguments or daemon file contents.
            if kernel_process_path(pid) != executable:
                continue
            start = subprocess.run(['/bin/ps', '-p', pid, '-o', 'lstart='], capture_output=True, text=True, timeout=5)
            if start.returncode or not start.stdout.strip():
                continue
            apps.setdefault(label, []).append((pid, executable, start.stdout.strip(), label))
            continue
        app = Path(executable.split(marker, 1)[0] + '.app')
        if app.is_symlink() or not app.is_dir() or not Path(executable).is_file():
            continue
        try:
            with (app / 'Contents/Info.plist').open('rb') as stream:
                info = plistlib.load(stream)
            if not isinstance(info, dict):
                continue
            domain = info.get('CFBundleIdentifier')
        except (OSError, ValueError, plistlib.InvalidFileException):
            continue
        if (not isinstance(domain, str) or not re.fullmatch(r'[A-Za-z0-9][A-Za-z0-9_.-]{0,254}', domain)
                or not (label == domain or label.startswith('application.' + domain + '.'))):
            continue
        if label == domain:
            # Service-style login items may use their bundle ID as argv[0].
            same_path = kernel_process_path(pid) == executable
        else:
            running = subprocess.run(['/usr/bin/pgrep', '-f', '^' + re.escape(executable) + r'($| )'], capture_output=True, text=True, timeout=5)
            same_path = running.returncode == 0 and pid in running.stdout.splitlines()
        start = subprocess.run(['/bin/ps', '-p', pid, '-o', 'lstart='], capture_output=True, text=True, timeout=5)
        if not same_path or start.returncode or not start.stdout.strip():
            continue
        names = tuple(sorted({name for key in ('CFBundleName', 'CFBundleExecutable')
                              if isinstance(name := info.get(key), str) and 0 < len(name) <= 255
                              and name not in {'.', '..'} and name.isprintable()
                              and '/' not in name and '\\' not in name}))
        record = (pid, executable, start.stdout.strip(), label)
        if names:
            record += (names,)
        apps.setdefault(domain, []).append(record)
    return {domain: tuple(records) for domain, records in apps.items()}


def application_still_running(record, apps):
    return any(record in records for records in apps.values())
