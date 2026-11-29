#!/usr/bin/env python3
"""Adds an app id to the Linux x64 list of verified-platforms.json (kept sorted), in the same commit as its proof.
Usage: aggiungi_verificata.py <id>"""
import json
import pathlib
import sys

path = pathlib.Path("apps/shiftanything-tauri-proof/verified-platforms.json")
data = json.loads(path.read_text())
listed = data["linux"]["x64"]
if sys.argv[1] not in listed:
    listed.append(sys.argv[1])
    listed.sort()
path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n")
print(len(listed), "apps verified on Linux x64")
