#!/usr/bin/env python3
"""Adds apps to the Linux x64 list of verified-platforms.json (kept sorted), in the same commit as their proof, and writes the
version each cycle proved in verified-versions.json (tools/versioni_provate.py refuses a list without it).
Usage: aggiungi_verificata.py ID=VERSION [ID=VERSION ...]   (VERSION: the tag the cycle ended on, as the report says it)"""
import json
import pathlib
import subprocess
import sys

pairs = [arg.partition("=") for arg in sys.argv[1:]]
if not pairs or any(not app or not version for app, _, version in pairs):
    sys.exit(__doc__)
path = pathlib.Path("apps/shiftanything-tauri-proof/verified-platforms.json")
data = json.loads(path.read_text())
listed = data["linux"]["x64"]
for app, _, _ in pairs:
    if app not in listed:
        listed.append(app)
listed.sort()
path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n")
for app, _, version in pairs:
    subprocess.run([sys.executable, "tools/versioni_provate.py", "set", "linux", "x64", app, version], check=True)
print(len(listed), "apps verified on Linux x64")
