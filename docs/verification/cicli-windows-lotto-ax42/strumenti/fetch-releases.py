"""Saves `gh api repos/<repo>/releases/tags/<tag>` of every tag of apps-ax42.json (the VM's runner reads
them instead of asking GitHub, whose anonymous quota the VM's address uses up) and prints the file names.
python3 fetch-releases.py <out-dir> [app ...]"""
import json, os, subprocess, sys
here = os.path.dirname(os.path.abspath(__file__))
out = sys.argv[1]; only = set(sys.argv[2:])
os.makedirs(out, exist_ok=True)
for a in json.load(open(os.path.join(here, 'apps-ax42.json'))):
    if only and a['id'] not in only: continue
    for tag in (a['old'], a['new']):
        name = f"{a['id']}-{tag}.json"
        r = subprocess.run(['gh', 'api', f"repos/{a['repo']}/releases/tags/{tag}"], capture_output=True, text=True, check=True)
        open(os.path.join(out, name), 'w').write(r.stdout)
        print(name)
