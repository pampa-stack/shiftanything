#!/usr/bin/env python3
"""Writes the cycle config of one app from two measured packages (lines of fetched.jsonl: repo, tag, name, size, sha256, the digest the release page
publishes, and whether they are equal). Usage: make-config.py <fetched.jsonl> <id> <repo> <old-tag> <new-tag> <proc> <like> <exe> <name,...> [wait] [leftover,...]"""
import json, sys
f, app, repo, old, new, proc, like, exe, names = sys.argv[1:10]
wait = int(sys.argv[10]) if len(sys.argv) > 10 else 25
left = sys.argv[11].split(',') if len(sys.argv) > 11 and sys.argv[11] else []
rows = [json.loads(l) for l in open(f)]
def pick(tag):
    r = [x for x in rows if x['repo'] == repo and x['tag'] == tag]
    assert len(r) == 1 and r[0]['match'], (tag, r)
    return {'tag': tag, 'name': r[0]['name'], 'size': r[0]['size'], 'sha256': r[0]['sha256']}
cfg = {'id': app, 'repo': repo, 'proc': proc, 'like': like, 'names': names.split(','), 'exes': [r'C:\Users\Administrator\AppData\Local\ShiftAnything\apps\%s\%s' % (app, exe)],
       'build': 1, 'wait': wait, 'old': pick(old), 'new': pick(new), 'leftovers': left}
print(json.dumps(cfg, indent=1))
