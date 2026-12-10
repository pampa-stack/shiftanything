#!/usr/bin/env python3
"""Adds one app to crates/core/src/windows_setups.rs: its row in APPS and the receipts (the measured size and SHA-256) of its two packages.
Usage: add-setup-app.py <fetched.jsonl> <id> <repo> <inno|nsis> <exe> <uninstaller> <exe|registry> <zero 0|1> <old-tag> <new-tag>
The rows go in sorted by id, the receipts by repository and tag."""
import json, re, sys
f, app, repo, fam, exe, unins, vfrom, zero, old, new = sys.argv[1:11]
rows = [json.loads(l) for l in open(f)]
path = 'crates/core/src/windows_setups.rs'
s = open(path).read()
def one(tag):
    r = [x for x in rows if x['repo'] == repo and x['tag'] == tag]
    assert len(r) == 1 and r[0]['match'], (tag, r)
    return r[0]
if f'id: "{app}"' in s:
    sys.exit(f'{app} already in the table')
row = (f'    Setup {{\n        id: "{app}",\n        repo: "{repo}",\n        installer: Installer::{"Inno" if fam == "inno" else "Nsis"},\n        scope: Scope::PerUser,\n'
       f'        exe: "{exe}",\n        uninstaller: "{unins}",\n        zero_revision: {"true" if zero == "1" else "false"},\n        version_from: VersionFrom::{"Exe" if vfrom == "exe" else "Registry"},\n    }},\n')
rec = ''
for tag in (old, new):
    r = one(tag)
    rec += (f'    Receipt {{ repo: "{repo}", tag: "{tag}", name: "{r["name"]}", size: {r["size"]:_}, sha256: "{r["sha256"]}" }},\n')
s = s.replace('pub const APPS: &[Setup] = &[];', 'pub const APPS: &[Setup] = &[\n' + row + '];') if 'pub const APPS: &[Setup] = &[];' in s else s.replace('pub const APPS: &[Setup] = &[\n', 'pub const APPS: &[Setup] = &[\n' + row, 1)
s = s.replace('pub const RECEIPTS: &[Receipt] = &[];', 'pub const RECEIPTS: &[Receipt] = &[\n' + rec + '];') if 'pub const RECEIPTS: &[Receipt] = &[];' in s else s.replace('pub const RECEIPTS: &[Receipt] = &[\n', 'pub const RECEIPTS: &[Receipt] = &[\n' + rec, 1)
open(path, 'w').write(s)
print('added', app)
