#!/usr/bin/env python3
"""Copy the proof of one cycle from target/lotto/<id>/proof into docs/verification/cicli-linux-lotto-29nov/<id>.

Usage: salva_prova.py <id>. Captures are renamed previous.png (old version) and current.png (new one);
only plain-text app logs are kept (no browser databases)."""
import pathlib
import shutil
import sys

app = sys.argv[1]
src = pathlib.Path("target/lotto") / app / "proof"
dst = pathlib.Path("docs/verification/cicli-linux-lotto-29nov") / app
dst.mkdir(parents=True, exist_ok=True)
for name in ("lifecycle.log", "desktop-entry.txt", "hashes.tsv", "user-data-before.txt", "left-after-remove.txt", "config-after-open-old.txt"):
    shutil.copy(src / name, dst / name)
for phase, target in (("open-old", "previous"), ("open-new", "current")):
    shutil.copy(src / "out" / f"{phase}.png", dst / f"{target}.png")
    shutil.copy(src / "out" / f"{phase}-window.txt", dst / f"{target}-window.txt")
    logs = dst / f"{target}-app-logs"
    shutil.rmtree(logs, ignore_errors=True)
    for log in sorted((src / "out" / f"{phase}-logs").glob("*")) if (src / "out" / f"{phase}-logs").is_dir() else []:
        data = log.read_bytes()
        if data and b"\0" not in data and len(data) < 100_000:
            logs.mkdir(exist_ok=True)
            (logs / log.name.lstrip(".")).write_bytes(data)
print("saved", dst)
