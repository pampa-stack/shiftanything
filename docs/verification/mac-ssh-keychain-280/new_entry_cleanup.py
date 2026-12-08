"""Opt-in proof cleanup: baseline entries are never removed. Own synthetic tool.

New entries are backed up inside the marked profile before exact-path removal.
Only metadata of baseline personal entries is read. No app data is printed.
"""
import hashlib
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
           'Saved Application State', 'HTTPStorages', 'WebKit')


def metadata(path):
    value = path.lstat()
    return (value.st_dev, value.st_ino, value.st_mode, value.st_size,
            value.st_mtime_ns, value.st_ctime_ns)


def entry_snapshot(login_home):
    result = {}
    roots_to_watch = [(login_home / 'Library' / folder, folder == 'Preferences')
                      for folder in WATCHED]
    roots_to_watch.append((login_home / '.config', False))
    for root, preferences in roots_to_watch:
        roots = [root, root / 'ByHost'] if preferences else [root]
        for directory in roots:
            if directory.is_symlink():
                raise RuntimeError(f'STOP symlinked watched directory: {directory}')
            if not directory.exists():
                continue
            with os.scandir(directory) as entries:
                for entry in entries:
                    path = directory / entry.name
                    if preferences and not entry.name.endswith('.plist'):
                        continue
                    result[str(path)] = metadata(path)
    return result


def preference_domain(path, login_home):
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
        self.observed = set()
        with (home / 'outside-baseline.json').open('x') as stream:
            json.dump(self.before, stream)

    def check(self):
        self.known_app_domains.update(self.app_domains(self.home))
        after = entry_snapshot(self.login_home)
        changed = sorted(path for path in self.before
                         if self.before[path] != after.get(path))
        domains = self.known_app_domains
        blocked = []
        for name in changed:
            path = Path(name)
            owned = any(path.name == domain or path.name == domain + '.plist' or path.name.startswith(domain + '.')
                        for domain in domains)
            if name in after and not owned and (system_shared_file_list(path, self.login_home) or system_help_cache(path, self.login_home)):
                print('NOTICE modificata dal sistema, non toccata: ' + name, flush=True)
                self.before[name] = after[name]
            elif (name in after and system_preference_name(path.name) and not owned):
                print('NOTICE existing system preference metadata: ' + name, flush=True)
                self.before[name] = after[name]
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
            elif name in after and (record := running_app_storage_record(
                    path, self.login_home, domains, self.launchd_apps, self.home)):
                current_labels = loaded_launchd_labels()
                if application_still_running(record, running_launchd_apps(current_labels & {record[3]})):
                    launchd_notice(path, record)
                    self.before[name] = after[name]
                else:
                    blocked.append(name)
            else:
                blocked.append(name)
        for name in sorted(after.keys() - self.before.keys() - self.observed):
            if running_app_storage_record(Path(name), self.login_home, domains, self.launchd_apps, self.home):
                raise RuntimeError('STOP new storage of another baseline app: never copied or removed:\n' + name)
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
        if paths:
            backup.mkdir(mode=0o700)  # Never overwrite/reuse an earlier backup.
            plan = self.home / 'outside-cleanup-paths.txt'
            with plan.open('x') as stream:
                stream.write('\n'.join(paths) + '\n')
            # Decide all domains before removing anything. A new ByHost file
            # must not cause defaults to touch a domain present in the baseline.
            old_domains = set()
            for name in self.before:
                try:
                    domain = preference_domain(Path(name), self.login_home)
                except RuntimeError:
                    # A baseline name outside the accepted new-domain grammar
                    # cannot equal a new domain we are permitted to delete.
                    continue
                if domain:
                    old_domains.add(domain[0])
            saved = {}
            for name in paths:
                domain = preference_domain(Path(name), self.login_home)
                if domain and domain[0] in old_domains:
                    raise RuntimeError(f'STOP new path belongs to an existing domain: {name}')
            for name in paths:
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
            for name in paths:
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
        self.check()
        remaining = sorted(entry_snapshot(self.login_home).keys() - self.before.keys())
        if remaining:
            raise RuntimeError('STOP new entries remain or reappeared after 10s:\n' + '\n'.join(remaining))
        print('PASS no new outside entries after 10s; cleanup never removed baseline entries', flush=True)
        if prior_failure:
            raise prior_failure
