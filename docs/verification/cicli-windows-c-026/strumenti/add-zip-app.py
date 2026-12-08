#!/usr/bin/env python3
"""Adds one app to the Windows x64 portable-ZIP table (crates/core/src/windows_zips.rs): the APPS row, the two receipts, the
catalog id in verified-platforms.json and the version it was proven on in verified-versions.json (#385, the update target
of the cycle), the row in the Tauri session fixtures, the id in the core test, and the CraftApp
constant when the app has none. Usage: add-zip-app.py <config.json> (see apps/*.json beside this file); run from the repository root."""
import json, re, sys
c = json.load(open(sys.argv[1])); root = '.'
def sub(path, old, new, count=1, must=True, skip_if=None):
    s = open(path).read()
    if skip_if and skip_if in s: return
    if old not in s:
        if must: sys.exit(f'{path}: anchor not found: {old[:60]}')
        return
    open(path, 'w').write(s.replace(old, new, count))
z = f'{root}/crates/core/src/windows_zips.rs'
rows = ''.join(f'''    Receipt {{
        repo: "{c['repo']}",
        tag: "{r['tag']}",
        name: "{r['name']}",
        size: {r['size']:_},
        sha256: "{r['sha256']}",
    }},
''' for r in (c['old'], c['new']))
sub(z, '];\n\n/// The repository, the `.0`', rows + '];\n\n/// The repository, the `.0`', skip_if=f'tag: "{c["old"]["tag"]}",\n        name: "{c["old"]["name"]}"')
sub(z, 'pub const APPS: &[(&str, &str, bool, &str)] = &[', f'pub const APPS: &[(&str, &str, bool, &str)] = &[("{c["id"]}", "{c["repo"]}", {str(c.get("zero", False)).lower()}, "{c.get("exe", "")}"), ', skip_if=f'("{c["id"]}", "{c["repo"]}"')
n = c['new']
sub(f'{root}/apps/shiftanything-tauri-proof/src/session.rs', '            ("pencil2d", "v0.7.2",', f'            ("{c["id"]}", "{n["tag"]}", "{n["name"]}", {n["size"]}, "{n["sha256"]}"),\n            ("pencil2d", "v0.7.2",', skip_if=f'("{c["id"]}", "{n["tag"]}", "{n["name"]}"')
sub(f'{root}/crates/core/src/platform.rs', 'for (id, tags) in [', f'for (id, tags) in [("{c["id"]}", [("{c["old"]["tag"]}", "{c["old"]["name"]}"), ("{n["tag"]}", "{n["name"]}")]), ', skip_if=f'for (id, tags) in [("{c["id"]}"')
vp = f'{root}/apps/shiftanything-tauri-proof/verified-platforms.json'
raw = open(vp).read(); d = json.loads(raw); l = d['windows']['x64']
if c['id'] not in l: l.append(c['id']); l.sort()
open(vp, 'w').write(json.dumps(d, indent=2) + ('\n' if raw.endswith('\n') else ''))
# The version the cycle proved: the one it updated to (tools/versioni_provate.py refuses an app that is not verified).
import subprocess
subprocess.run([sys.executable, f'{root}/tools/versioni_provate.py', 'set', 'windows', 'x64', c['id'], n['tag']], check=True)
cur = f'{root}/crates/core/src/curated.rs'; s = open(cur).read()
const = c['id'].upper().replace('-', '_')
if f'id: "{c["id"]}",' not in s:
    blk = f'''pub const {const}: crate::CraftApp = crate::CraftApp {{
    id: "{c['id']}",
    name: "{c['name']}",
    tagline: "{c['tagline']}",
    repo: "{c['repo']}",
    former_repo: None,
    former_ids: &[],
    former_names: &[],
    former_bundles: &[],
    color: [90, 130, 190],
    ink_light: [45, 70, 120],
    ink_dark: [180, 205, 240],
    kind: crate::catalog::AppKind::Community,
    publisher: "{c['publisher']}",
    msi_publisher: None,
    bundle: None,
    site: Some("https://github.com/{c['repo']}"),
    mac_bundle_name: None,
    mac_team: None,
}};

'''
    s = s.replace('pub const FRPC_DESKTOP: crate::CraftApp', blk + 'pub const FRPC_DESKTOP: crate::CraftApp', 1)
    s = s.replace('    FRPC_DESKTOP,\n', f'    FRPC_DESKTOP,\n    {const},\n', 1)
    open(cur, 'w').write(s)
    # A new constant must not be offered off Windows: the list of apps known only for their reviewed Windows package.
    sub(f'{root}/crates/core/src/platform.rs', '        crate::curated::FRPC_DESKTOP.id,\n', f'        crate::curated::FRPC_DESKTOP.id,\n        crate::curated::{const}.id,\n')
