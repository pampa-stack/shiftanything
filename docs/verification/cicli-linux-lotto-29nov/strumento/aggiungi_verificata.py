#!/usr/bin/env python3
"""Put an app id in the Linux x64 list of verified-platforms.json (kept sorted, same layout)."""
import json
import sys

path = "apps/shiftanything-tauri-proof/verified-platforms.json"
raw = open(path, encoding="utf-8").read()
data = json.loads(raw)
assert json.dumps(data, indent=2) + "\n" == raw, "unexpected layout of verified-platforms.json"
for app in sys.argv[1:]:
    linux = data["linux"]["x64"]
    if app in linux:
        sys.exit(f"{app} is already verified on Linux x64")
    linux.append(app)
    linux.sort()
open(path, "w", encoding="utf-8").write(json.dumps(data, indent=2) + "\n")
print("added", *sys.argv[1:])
