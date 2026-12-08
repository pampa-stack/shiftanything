"""Explicit MAIN b477 policy: identifiers everywhere, metadata only, no cleanup."""
import json
from pathlib import Path
import re
import stat
import time

from new_entry_cleanup import WATCHED, entry_snapshot, opaque_tcc


def identifier_set(values):
    result = set()
    for value in values:
        if (not isinstance(value, str) or not value.strip() or len(value) > 255
                or not value.isprintable() or '/' in value or '\\' in value):
            raise RuntimeError('STOP invalid app identifier metadata')
        result.add(value.strip().casefold())
    return result


def read_identity_seed(path, home):
    path = Path(path)
    if (path.parent != home.parent or path.is_symlink() or not path.is_file()
            or path.stat().st_size > 65536 or not (path.parent / '.shift-owned').is_file()):
        raise RuntimeError('STOP identity seed must be an owned proof metadata file')
    value = json.loads(path.read_text())
    if not isinstance(value, dict) or not isinstance(value.get('identifiers'), list):
        raise RuntimeError('STOP invalid app identity seed')
    identifiers = identifier_set(value['identifiers'])
    if not identifiers:
        raise RuntimeError('STOP empty app identity seed')
    return identifiers


def entry_description(value):
    if value is None:
        return 'type=absent; size=0; stat=None; errno=absent'
    kind = ('directory' if stat.S_ISDIR(value[2]) else
            'regular' if stat.S_ISREG(value[2]) else
            'socket' if stat.S_ISSOCK(value[2]) else
            'pipe' if stat.S_ISFIFO(value[2]) else 'other')
    return f'type={kind}; size={value[3]}; stat={value[:6]}; errno=' + ('EPERM' if opaque_tcc(value) else 'none')


def reviewed_identifiers(recipe):
    """Both preflight receipts seed the guard before installation can write."""
    names = {recipe['id'], recipe['name'], recipe['mac_bundle_name'], *recipe.get('former_bundle_names', [])}
    if len(recipe['packages']) != 2:
        raise RuntimeError('STOP identity seed requires the two reviewed packages')
    for package in recipe['packages']:
        identity = package['identity']
        names.update(identity[key] for key in ('CFBundleIdentifier', 'CFBundleName', 'CFBundleExecutable')
                     if isinstance(identity.get(key), str) and identity[key].strip())
        teams = {line.removeprefix('TeamIdentifier=') for line in package['signature_identity']
                 if line.startswith('TeamIdentifier=') and line != 'TeamIdentifier=not set'}
        signers = [re.fullmatch(r'origin=Developer ID Application: (.+) \(([A-Z0-9]+)\)', line)
                   for line in package['gatekeeper']]
        signers = [match for match in signers if match]
        if ('source=Notarized Developer ID' not in package['gatekeeper'] or len(teams) != 1
                or len(signers) != 1 or signers[0].group(2) not in teams):
            raise RuntimeError('STOP identity seed lacks matching notarized signer/team')
        names.update(teams); names.add(signers[0].group(1))
    return identifier_set(names)


class IdentityEntryGuard:
    def __init__(self, login_home, home, identifiers, collect, tcc_clear=None):
        self.login_home, self.home, self.collect = login_home, home, collect
        self.tcc_clear = tcc_clear
        if not (home / '.shift280-profile').is_file():
            raise RuntimeError('STOP private cleanup profile marker missing')
        self.identifiers = identifier_set(identifiers)
        if not self.identifiers:
            raise RuntimeError('STOP empty app identifier list')
        self.roots = [login_home / 'Library' / folder for folder in WATCHED] + [login_home / '.config']
        self.identifiers.update(identifier_set(collect(home)))
        self.before = entry_snapshot(login_home)
        self.initial = dict(self.before)
        self.assert_no_owned(self.before)
        with (home / 'outside-baseline.json').open('x') as stream:
            json.dump(self.before, stream)
        print('APP IDENTIFIERS', json.dumps(sorted(self.identifiers)), flush=True)
        for name, value in sorted(self.before.items()):
            if opaque_tcc(value):
                print(f'BASELINE opaque: {name}; {entry_description(value)}', flush=True)

    def assert_no_owned(self, snapshot):
        matches = [name for name in sorted(snapshot)
                   if any(identifier in str(Path(name).relative_to(self.login_home)).casefold()
                          for identifier in self.identifiers)]
        if matches:
            raise RuntimeError('STOP app identifiers outside profile:\n' + '\n'.join(matches))

    def check(self):
        additions = identifier_set(self.collect(self.home)) - self.identifiers
        if additions:
            print('APP IDENTIFIERS ADDED', json.dumps(sorted(additions)), flush=True)
            self.identifiers.update(additions)
        after = entry_snapshot(self.login_home)
        self.assert_no_owned(after)
        blocked = []
        opaque_clear = {}
        for name in sorted(self.before.keys() | after.keys()):
            old, new = self.before.get(name), after.get(name)
            if old == new:
                continue
            path = Path(name)
            root = next((root for root in self.roots if path.is_relative_to(root)), None)
            if root is None:
                blocked.append(name); continue
            relative = path.relative_to(root)
            anchor = root / relative.parts[0] if relative.parts else root
            original_anchor = self.initial.get(str(anchor))
            first_level = len(relative.parts) <= 1
            unsafe = any(value is not None and not (stat.S_ISDIR(value[2]) or stat.S_ISREG(value[2])
                                                   or stat.S_ISSOCK(value[2]) or stat.S_ISFIFO(value[2]))
                         for value in (old, new))
            type_changed = old is not None and new is not None and stat.S_IFMT(old[2]) != stat.S_IFMT(new[2])
            opaque_state_changed = opaque_tcc(old) != opaque_tcc(new)
            opaque_changed = opaque_tcc(old) and opaque_tcc(new)
            if opaque_changed:
                try:
                    opaque_clear[name] = self.tcc_clear is not None and self.tcc_clear(self.identifiers, path) is True
                except Exception:
                    raise RuntimeError('STOP TCC evidence unavailable for changed opaque directory: ' + name) from None
            opaque_without_evidence = opaque_changed and not opaque_clear[name]
            if (unsafe or type_changed or opaque_state_changed
                    or opaque_without_evidence
                    or (first_level and (old is None or new is None))
                    or (not first_level and (original_anchor is None or not stat.S_ISDIR(original_anchor[2])))):
                blocked.append(name)
                print(f'STOP METADATA {name}; before_stat={old}; after_stat={new}', flush=True)
                continue
            if opaque_changed:
                print(f'NOTICE TCC opaque directory without app identifiers: {name}; '
                      'no observed TCC grant covering this directory; prompts=0 over whole cycle; contents not covered', flush=True)
            print(f'NOTICE unrelated metadata, never touched: {name}; {entry_description(new)}; '
                  f'before_stat={old}; after_stat={new}', flush=True)
        if blocked:
            raise RuntimeError('STOP new first-level entry or unsafe metadata change:\n' + '\n'.join(blocked))
        self.before = after

    def finish(self, _real_env, wait=time.sleep):
        # No copying, defaults writes or deletion under the new STOP policy.
        self.check()
        wait(10)
        self.check()
        self.assert_no_owned(self.before)
        print('FINAL APP IDENTIFIERS', json.dumps(sorted(self.identifiers)), flush=True)
        for name, value in sorted(self.before.items()):
            if opaque_tcc(value):
                print(f'FINAL opaque: {name}; {entry_description(value)}; '
                      f'baseline_stat={self.initial.get(name)}', flush=True)
        print('PASS no app identifiers in readable paths outside profile after 10s; '
              'TCC opaque contents not covered; no personal entries copied or removed', flush=True)
