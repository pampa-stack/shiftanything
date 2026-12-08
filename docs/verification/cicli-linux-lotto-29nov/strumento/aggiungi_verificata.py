#!/usr/bin/env python3
"""Put apps in the Linux x64 list of verified-platforms.json (kept sorted, same layout) and write the version each cycle
proved in verified-versions.json (tools/versioni_provate.py refuses a list without it).
Usage: aggiungi_verificata.py ID=VERSION [ID=VERSION ...]   (VERSION: the tag the cycle ended on, as the report says it)"""
import json
import subprocess
import sys

pairs = [arg.partition("=") for arg in sys.argv[1:]]
if not pairs or any(not app or not version for app, _, version in pairs):
    sys.exit(__doc__)
path = "apps/shiftanything-tauri-proof/verified-platforms.json"
raw = open(path, encoding="utf-8").read()
data = json.loads(raw)
assert json.dumps(data, indent=2) + "\n" == raw, "unexpected layout of verified-platforms.json"
for app, _, _ in pairs:
    linux = data["linux"]["x64"]
    if app in linux:
        sys.exit(f"{app} is already verified on Linux x64")
    linux.append(app)
    linux.sort()
open(path, "w", encoding="utf-8").write(json.dumps(data, indent=2) + "\n")
for app, _, version in pairs:
    subprocess.run([sys.executable, "tools/versioni_provate.py", "set", "linux", "x64", app, version], check=True)
print("added", *(app for app, _, _ in pairs))
