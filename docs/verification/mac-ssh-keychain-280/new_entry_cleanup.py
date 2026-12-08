"""Opt-in proof cleanup: baseline entries are never removed. Own synthetic tool.

New entries are backed up inside the marked profile before exact-path removal.
Only metadata of baseline personal entries is read. No app data is printed.
"""
import hashlib
import errno
import json
import os
from pathlib import Path
import re
import shutil
import stat
import subprocess
import time
from system_preferences import (system_preference_name, system_shared_file_list, system_help_cache,
                                loaded_launchd_labels, loaded_preference_label, launchd_notice,
                                running_launchd_apps, application_still_running, running_app_storage_record)


WATCHED = ('Preferences', 'Application Support', 'Caches',
           'Saved Application State', 'HTTPStorages', 'WebKit', 'Containers',
           'Group Containers', 'Logs', 'LaunchAgents', 'Cookies')
TCC_EPERM = 'unreadable:TCC:EPERM'


def opaque_tcc(value):
    return value is not None and len(value) == 7 and value[-1] == TCC_EPERM


def metadata(path):
    value = path.lstat()
    return (value.st_dev, value.st_ino, value.st_mode, value.st_size,
            value.st_mtime_ns, value.st_ctime_ns)


def entry_snapshot(login_home):
    """Every descendant's lstat metadata; never values or symlink targets."""
    result = {}
    roots = [login_home / 'Library' / folder for folder in WATCHED]
    roots.append(login_home / '.config')
    for root in roots:
        if root.is_symlink() or (root.name == 'Preferences' and (root / 'ByHost').is_symlink()):
            raise RuntimeError(f'STOP symlinked watched directory: {root}')
        if not root.exists():
            continue
        pending = [root]
        while pending:
            directory = pending.pop()
            try:
                # Check immediately before scanning, without following a link
                # swapped into a directory observed earlier in this walk.
                if not stat.S_ISDIR(directory.lstat().st_mode):
                    raise RuntimeError(f'STOP watched directory changed type: {directory}')
                with os.scandir(directory) as entries:
                    for entry in entries:
                        path = directory / entry.name
                        value = entry.stat(follow_symlinks=False)
                        result[str(path)] = (value.st_dev, value.st_ino, value.st_mode,
                                             value.st_size, value.st_mtime_ns, value.st_ctime_ns)
                        if stat.S_ISDIR(value.st_mode):
                            pending.append(path)
            except OSError as error:
                # MAIN's explicit exception: retain the directory's own stat
                # and the EPERM state, never silently omit a protected tree.
                if (error.errno == errno.EPERM and error.filename == str(directory)
                        and directory.is_relative_to(login_home / 'Library')
                        and not directory.is_symlink() and directory.is_dir()):
                    result[str(directory)] = (*metadata(directory), TCC_EPERM)
                    continue
                raise RuntimeError(f'STOP cannot snapshot watched directory metadata: {directory}: {error}') from error
    return result


def preference_domain(path, login_home):
    if not path.name.endswith('.plist'):
        return None
    prefs = login_home / 'Library/Preferences'
    if path.parent == prefs:
        domain, byhost = path.name.removesuffix('.plist'), False
    elif path.parent == prefs / 'ByHost':
        match = re.fullmatch(r'(.+)\.([a-fA-F0-9]{8}(?:-[a-fA-F0-9]{4}){3}-[a-fA-F0-9]{12})\.plist', path.name)
        if not match:
            raise RuntimeError(f'STOP cannot identify new ByHost domain: {path}')
        domain, byhost = match.group(1), True
    else:
        return None
    if (not re.fullmatch(r'[A-Za-z0-9][A-Za-z0-9_.-]{0,254}', domain)
            or domain in {'NSGlobalDomain', 'NSArgumentDomain', 'NSRegistrationDomain'}):
        raise RuntimeError(f'STOP cannot identify new preference domain: {path}')
    return domain, byhost


def new_tree_digest(path):
    """Verify copies of NEW entries only, never inspect baseline entry contents."""
    digest = hashlib.sha256()
    def visit(current, relative):
        if os.path.ismount(current):
            raise RuntimeError(f'STOP mounted new entry, not copied or removed: {current}')
        mode = current.lstat().st_mode
        digest.update(str(relative).encode() + b'\0')
        if stat.S_ISLNK(mode):
            digest.update(b'L' + os.fsencode(os.readlink(current)))
        elif stat.S_ISDIR(mode):
            digest.update(b'D')
            for child in sorted(current.iterdir()):
                visit(child, relative / child.name)
        elif stat.S_ISREG(mode):
            digest.update(b'F')
            with current.open('rb') as stream:
                for block in iter(lambda: stream.read(1024 * 1024), b''):
                    digest.update(block)
        else:
            raise RuntimeError(f'STOP unsupported new entry: {current}')
    visit(path, Path('.'))
    return digest.digest()


class NewEntryCleanup:
    def __init__(self, login_home, home, app_domains):
        self.login_home, self.home = login_home, home
        self.app_domains = app_domains
        self.known_app_domains = set()
        if not (home / '.shift280-profile').is_file():
            raise RuntimeError('STOP private cleanup profile marker missing')
        self.launchd_labels = loaded_launchd_labels()
        self.launchd_apps = running_launchd_apps(self.launchd_labels)
        self.before = entry_snapshot(login_home)
        self.sentry_root = login_home / 'Library/Caches/io.sentry'
        self.sentry_root_metadata = self.before.get(str(self.sentry_root))
        self.sentry_projects = {name: value for name, value in self.before.items()
                                if Path(name).parent == self.sentry_root
                                and re.fullmatch(r'[a-fA-F0-9]{40}', Path(name).name)
                                and stat.S_ISDIR(value[2]) and not opaque_tcc(value)}
        self.observed = set()
        self.opaque_reported = set()
        for name, value in sorted(self.before.items()):
            if opaque_tcc(value):
                print(f'BASELINE non leggibile per TCC: {name}; stat={value[:-1]}; errno=EPERM', flush=True)
        with (home / 'outside-baseline.json').open('x') as stream:
            json.dump(self.before, stream)

    def check(self, after=None):
        self.known_app_domains.update(self.app_domains(self.home))
        after = entry_snapshot(self.login_home) if after is None else after
        changed = sorted(path for path in self.before
                         if self.before[path] != after.get(path))
        domains = self.known_app_domains
        blocked = []
        for name in sorted(self.before.keys() | after.keys()):
            if opaque_tcc(self.before.get(name)) or opaque_tcc(after.get(name)):
                if self.before.get(name) != after.get(name):
                    blocked.append(name)
                elif name not in self.opaque_reported:
                    print(f'NOTICE non leggibile per TCC, invariata: {name}; stat={after[name][:-1]}; errno=EPERM', flush=True)
                    self.opaque_reported.add(name)
        current_processes = {}
        def continuously_running(record):
            if record not in current_processes:
                labels = loaded_launchd_labels()
                current_processes[record] = application_still_running(
                    record, running_launchd_apps(labels & {record[3]}))
            return current_processes[record]
        def owned_path(path):
            return any(part == domain or part == domain + '.plist' or part.startswith(domain + '.')
                       for part in path.relative_to(self.login_home).parts for domain in domains)
        def system_tree(path):
            # Only trees that existed before this proof receive the existing
            # precise system exception. A wholly new tree still stops.
            anchors = (self.login_home / 'Library/Application Support/com.apple.sharedfilelist',
                       self.login_home / 'Library/Caches/com.apple.helpd')
            return (any(str(anchor) in self.before and path.is_relative_to(anchor) for anchor in anchors)
                    and (system_shared_file_list(path, self.login_home) or system_help_cache(path, self.login_home)))
        def existing_sentry_project(path):
            # MAIN's shared SDK cache exception: an original project directory,
            # never a new hash/root, a linked entry or a replaced directory.
            if not path.is_relative_to(self.sentry_root) or path == self.sentry_root:
                return False
            anchor = self.sentry_root / path.relative_to(self.sentry_root).parts[0]
            original = self.sentry_projects.get(str(anchor))
            root_now, anchor_now = after.get(str(self.sentry_root)), after.get(str(anchor))
            return (original is not None and self.sentry_root_metadata is not None
                    and root_now is not None and anchor_now is not None
                    and self.sentry_root_metadata[:3] == root_now[:3]
                    and stat.S_ISDIR(root_now[2])
                    and original[:3] == anchor_now[:3]
                    and not opaque_tcc(anchor_now) and not path.is_symlink()
                    and (path.is_file() or path.is_dir())
                    and path.resolve().is_relative_to(anchor.resolve())
                    and anchor.resolve().parent == self.sentry_root.resolve())
        for name in changed:
            path = Path(name)
            owned = owned_path(path)
            if opaque_tcc(self.before.get(name)) or opaque_tcc(after.get(name)):
                continue  # Opaque-state/stat changes are already unconditional STOPs.
            if name in after and not owned and system_tree(path):
                print('NOTICE modificata dal sistema, non toccata: ' + name, flush=True)
                self.before[name] = after[name]
            elif name in after and not owned and existing_sentry_project(path):
                print('NOTICE existing Sentry project, never touched: ' + name, flush=True)
                self.before[name] = after[name]
            elif (name in after and path.parent in {self.login_home / 'Library/Preferences',
                                                    self.login_home / 'Library/Preferences/ByHost',
                                                    self.login_home / 'Library/Caches'}
                  and system_preference_name(path.name) and not owned):
                if path.is_file() and not path.is_symlink():
                    print('NOTICE existing system preference metadata: ' + name, flush=True)
                    self.before[name] = after[name]
                else:
                    blocked.append(name)
            elif name in after and (label := loaded_preference_label(
                    path, self.login_home / 'Library/Preferences', self.launchd_labels, domains, self.launchd_apps)):
                current_labels = loaded_launchd_labels()
                if ((isinstance(label, str) and label in current_labels) or
                        (isinstance(label, tuple) and application_still_running(
                            label, running_launchd_apps(current_labels)))):
                    launchd_notice(path, label)
                    self.before[name] = after[name]
                else:
                    blocked.append(name)
            elif name in after and not owned and (record := running_app_storage_record(
                    path, self.login_home, domains, self.launchd_apps, self.home)):
                if continuously_running(record):
                    launchd_notice(path, record)
                    self.before[name] = after[name]
                else:
                    blocked.append(name)
            else:
                blocked.append(name)
        for name in sorted(after.keys() - self.before.keys() - self.observed):
            path = Path(name)
            if opaque_tcc(after[name]):
                continue  # A new unreadable tree cannot be backed up or removed.
            if not owned_path(path) and system_tree(path):
                print('NOTICE new file in existing system tree, never touched: ' + name, flush=True)
                self.before[name] = after[name]
                continue
            if path.is_relative_to(self.sentry_root):
                if not owned_path(path) and existing_sentry_project(path):
                    print('NOTICE existing Sentry project, new descendant never touched: ' + name, flush=True)
                    self.before[name] = after[name]
                    continue
                blocked.append(name)
                continue
            record = (None if owned_path(path) else running_app_storage_record(
                path, self.login_home, domains, self.launchd_apps, self.home))
            if record:
                anchor = path
                for folder in ('Application Support', 'Caches', 'HTTPStorages', 'Containers'):
                    base = self.login_home / 'Library' / folder
                    if path.is_relative_to(base):
                        anchor = base / path.relative_to(base).parts[0]
                        break
                if path != anchor and str(anchor) in self.before and continuously_running(record):
                    launchd_notice(path, record)
                    self.before[name] = after[name]
                    continue
                raise RuntimeError('STOP new storage of another baseline app: never copied or removed:\n' + name)
            if any(str(parent) in self.before for parent in path.parents):
                blocked.append(name)
                continue
            print('CREATED outside profile: ' + name, flush=True)
            self.observed.add(name)
        if blocked:
            raise RuntimeError('STOP existing entries changed outside profile:\n' + '\n'.join(blocked))

    def finish(self, real_env, wait=time.sleep, run=subprocess.run):
        """Caller has stopped all private app processes. Even failed proofs clean NEW entries."""
        prior_failure = None
        try:
            self.check()
        except RuntimeError as error:
            prior_failure = error
        current = entry_snapshot(self.login_home)
        paths = sorted(current.keys() - self.before.keys())
        new_sentry = [name for name in paths if Path(name).is_relative_to(self.sentry_root)]
        if new_sentry:
            raise RuntimeError('STOP new Sentry cache/project/direct entry: never copied or removed:\n' + '\n'.join(new_sentry))
        # A new descendant of a personal baseline directory is a STOP, not a
        # newly attributable app tree. Never inspect, back up or delete it.
        nested = [name for name in paths if any(str(parent) in self.before for parent in Path(name).parents)]
        # Preserve the existing-domain check even for newly nested ByHost files.
        old_domains = set()
        for name in self.before:
            try:
                domain = preference_domain(Path(name), self.login_home)
            except RuntimeError:
                continue
            if domain:
                old_domains.add(domain[0])
        for name in paths:
            domain = preference_domain(Path(name), self.login_home)
            if domain and domain[0] in old_domains:
                raise RuntimeError(f'STOP new path belongs to an existing domain: {name}')
        if nested:
            raise RuntimeError('STOP new entries inside existing directories: never copied or removed:\n' + '\n'.join(nested))
        new_opaque = [name for name in paths if opaque_tcc(current[name])]
        if new_opaque:
            raise RuntimeError('STOP new unreadable entries: never copied or removed:\n' + '\n'.join(new_opaque))
        new_recent = [name for name in paths if (system_shared_file_list(Path(name), self.login_home)
                                                or system_help_cache(Path(name), self.login_home))]
        if new_recent:
            raise RuntimeError('STOP new macOS protected cache/recent-items entry: never copied or removed:\n' + '\n'.join(new_recent))
        new_other_storage = [name for name in paths if running_app_storage_record(
            Path(name), self.login_home, self.known_app_domains, self.launchd_apps, self.home)]
        if new_other_storage:
            raise RuntimeError('STOP new storage of another baseline app: never copied or removed:\n' + '\n'.join(new_other_storage))
        cleanup_env = dict(real_env, HOME=str(self.login_home))
        cleanup_env['LC_ALL'] = 'C'
        for key in ('CFFIXED_USER_HOME', 'XDG_CONFIG_HOME', 'XDG_DATA_HOME',
                    'XDG_CACHE_HOME', 'CRAFT_VERSIONS_FILE'):
            cleanup_env.pop(key, None)
        backup = self.home / '.outside-backup'
        path_names = set(paths)
        cleanup_roots = [name for name in paths if not any(str(parent) in path_names for parent in Path(name).parents)]
        if paths:
            backup.mkdir(mode=0o700)  # Never overwrite/reuse an earlier backup.
            plan = self.home / 'outside-cleanup-paths.txt'
            with plan.open('x') as stream:
                stream.write('\n'.join(paths) + '\n')
            saved = {}
            for name in cleanup_roots:
                path = Path(name)
                if path.is_symlink() or not (path.is_file() or path.is_dir()):
                    raise RuntimeError(f'STOP unsafe new entry, not removed: {path}')
                target = backup / path.relative_to(self.login_home)
                target.parent.mkdir(parents=True, exist_ok=True)
                before_copy = metadata(path)
                original_digest = new_tree_digest(path)
                if path.is_dir():
                    shutil.copytree(path, target, symlinks=True)
                else:
                    shutil.copy2(path, target, follow_symlinks=False)
                if (metadata(path) != before_copy or new_tree_digest(path) != original_digest
                        or new_tree_digest(target) != original_digest):
                    raise RuntimeError(f'STOP new entry changed while backing up: {path}')
                print(f'BACKUP {path} -> {target}', flush=True)
                saved[name] = (before_copy, original_digest)
            print('PASS all new entries backed up before removal', flush=True)
            print('CLEANUP ENV HOME=login-home; CFFIXED_USER_HOME absent', flush=True)
            for name in cleanup_roots:
                path = Path(name)
                if (metadata(path) != saved[name][0]
                        or new_tree_digest(path) != saved[name][1]):
                    raise RuntimeError(f'STOP new entry changed after backup: {path}')
                domain = preference_domain(path, self.login_home)
                if domain:
                    args = ['/usr/bin/defaults'] + (['-currentHost'] if domain[1] else [])
                    outcome = run([*args, 'delete', domain[0]], env=cleanup_env,
                                  capture_output=True, timeout=15)
                    if outcome.returncode:
                        expected = f'Domain ({domain[0]}) not found.'.encode()
                        missing = (outcome.returncode == 1 and expected in outcome.stderr
                                   and b'Defaults have not been changed.' in outcome.stderr)
                        if not missing:
                            raise RuntimeError(f'STOP defaults delete failed for NEW domain: {path}')
                        print('NOTICE new domain absent from defaults cache: ' + str(path), flush=True)
                if path.exists() or path.is_symlink():
                    if path.is_symlink():
                        raise RuntimeError(f'STOP new entry became a symlink: {path}')
                    if path.is_dir():
                        shutil.rmtree(path)
                    else:
                        path.unlink()
                print('REMOVED exact new path: ' + name, flush=True)
        for name in sorted(self.observed - set(paths)):
            print('ABSENT before cleanup, no removal: ' + name, flush=True)
        wait(10)
        final = entry_snapshot(self.login_home)
        self.check(after=final)
        for name, value in sorted(final.items()):
            if opaque_tcc(value):
                if self.before.get(name) != value:
                    raise RuntimeError('STOP unreadable directory metadata/state changed: ' + name)
                print(f'FINAL NOTICE non leggibile per TCC, invariata: {name}; stat={value[:-1]}; errno=EPERM', flush=True)
        remaining = sorted(final.keys() - self.before.keys())
        if remaining:
            raise RuntimeError('STOP new entries remain or reappeared after 10s:\n' + '\n'.join(remaining))
        print('PASS no new outside entries after 10s; cleanup never removed baseline entries', flush=True)
        if prior_failure:
            raise prior_failure
