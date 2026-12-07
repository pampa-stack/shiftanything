import json, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
repos = json.load(open(sys.argv[1]))
out = sys.argv[2]
names = sorted(repos, key=lambda n: -repos[n][0])
def q(chunk):
    parts = []
    for i, n in enumerate(chunk):
        o, r = n.split('/', 1)
        parts.append(f'r{i}: repository(owner:{json.dumps(o)}, name:{json.dumps(r)}) {{ nameWithOwner stargazerCount isArchived licenseInfo {{ spdxId }} releases(first:6, orderBy:{{field:CREATED_AT, direction:DESC}}) {{ nodes {{ tagName isPrerelease isDraft publishedAt releaseAssets(first:60) {{ nodes {{ name size }} }} }} }} }}')
    return 'query {' + ' '.join(parts) + '}'
def run(chunk):
    r = subprocess.run(['gh', 'api', 'graphql', '-f', 'query=' + q(chunk)], capture_output=True, text=True)
    if r.returncode and not r.stdout: return [('ERR', r.stderr[:200])]
    d = json.loads(r.stdout).get('data') or {}
    return [v for v in d.values() if v]
chunks = [names[i:i+25] for i in range(0, len(names), 25)]
res = []
with ThreadPoolExecutor(4) as ex:
    for part in ex.map(run, chunks): res.extend(part)
json.dump(res, open(out, 'w'))
print(len(res))
