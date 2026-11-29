"""Desktop apps of the catalog not yet verified on Windows x64 whose newest stable GitHub releases
carry an MSI that is not for ARM: python3 scan-msi.py <repo root> <out.json> (needs an authenticated gh)."""
import json, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
root = sys.argv[1]
apps = json.load(open(f'{root}/crates/core/curated.json'))
ver = json.load(open(f'{root}/apps/shiftanything-tauri-proof/verified-platforms.json'))
done = set(ver['windows']['x64']) | {'sniffnet', 'deskflow', 'normcap'}
cands = [a for a in apps if a['delivery'] == 'desktop' and a['id'] not in done and a.get('repo', '').startswith('https://github.com/')]
ARM = re.compile(r'(arm64|aarch64|arm)', re.I)
def scan(a):
    repo = a['repo'].removeprefix('https://github.com/').strip('/')
    rel_src = (a.get('release') or {}).get('source', '')
    m = re.match(r'https://github.com/([^/]+/[^/]+)/releases', rel_src)
    if m: repo = m.group(1)
    r = subprocess.run(['gh', 'api', f'repos/{repo}/releases?per_page=8'], capture_output=True, text=True)
    if r.returncode: return (a['id'], repo, 'ERR', [])
    rels = [x for x in json.loads(r.stdout) if not x['draft'] and not x['prerelease']]
    out = []
    for x in rels:
        msis = [s for s in x['assets'] if s['name'].lower().endswith('.msi') and not ARM.search(s['name'])]
        out.append((x['tag_name'], x['published_at'][:10], [(s['name'], s['size']) for s in msis]))
    return (a['id'], repo, (a.get('stars') or {}).get('count'), out)
with ThreadPoolExecutor(8) as ex:
    res = list(ex.map(scan, cands))
json.dump(res, open(sys.argv[2], 'w'))
for id_, repo, stars, out in sorted(res, key=lambda r: -(r[2] if isinstance(r[2], int) else 0)):
    if not out or not out[0][2]: continue
    withmsi = [o for o in out if o[2]]
    print(id_, repo, stars, '| newest stable', out[0][0], out[0][1], '| msi releases', [(o[0], [n for n, _ in o[2]]) for o in withmsi[:2]])
